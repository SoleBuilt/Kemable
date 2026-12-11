<script lang="ts" module>
  import { appWindow } from "../ipc";
  import { readPref, writePref } from "../store";

  export type ThemeChoice = "system" | "light" | "dark";
  /** The accent: black and white, or the orange of ERP Tinh gọn. Only the accent tokens differ. */
  export type StyleChoice = "mono" | "orange";

  /** What Settings keeps, remembered in the data folder across launches (docs/decisions/0019-data-folder.md). */
  export interface Settings {
    theme: ThemeChoice;
    style: StyleChoice;
    /** Windows 11 Mica behind the toolbar and sidebar. */
    mica: boolean;
    compactRows: boolean;
    /** The row cap a run stops at; null keeps every row. */
    rowCap: number | null;
    /** After CREATE DATABASE succeeds, the rest of the script runs in it. */
    followCreatedDatabase: boolean;
    /** VS Code's zoom level: 0 is 100 %, each step 20 % more or less (Ctrl+=, Ctrl+-, Ctrl+0). */
    zoomLevel: number;
    /** Ask GitHub Releases for a newer version once at launch (docs/decisions/0028-updates.md). */
    checkForUpdates: boolean;
  }

  /** The zoom levels on offer: 58 % to 249 %. */
  export const ZOOM_MIN = -3;
  export const ZOOM_MAX = 5;

  /** A zoom level's factor, as VS Code reckons it: 1.2 to the level. */
  export function zoomFactor(level: number): number {
    return 1.2 ** level;
  }

  export function zoomPercent(level: number): number {
    return Math.round(zoomFactor(level) * 100);
  }

  /** Zooms the window's content to `level`; a level out of range is brought in. */
  export function applyZoom(level: number): number {
    const kept = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, Math.round(level)));
    void appWindow.setZoom(zoomFactor(kept)).catch(() => {});
    return kept;
  }

  /** The row caps on offer; null keeps every row. */
  export const ROW_CAPS: (number | null)[] = [1_000, 10_000, 100_000, 500_000, 1_000_000, null];

  const DEFAULTS: Settings = {
    theme: "system",
    style: "mono",
    mica: false,
    compactRows: false,
    rowCap: 1_000,
    followCreatedDatabase: true,
    zoomLevel: 0,
    checkForUpdates: true,
  };

  export function readSettings(): Settings {
    try {
      const kept = readPref("settings");
      const saved = (typeof kept === "object" && kept !== null ? kept : {}) as Partial<Settings>;
      return {
        theme: saved.theme === "light" || saved.theme === "dark" ? saved.theme : "system",
        style: saved.style === "orange" ? "orange" : "mono",
        mica: saved.mica === true,
        compactRows: saved.compactRows === true,
        rowCap: saved.rowCap === null || ROW_CAPS.includes(saved.rowCap ?? -1) ? (saved.rowCap ?? null) : DEFAULTS.rowCap,
        followCreatedDatabase: saved.followCreatedDatabase !== false,
        zoomLevel:
          typeof saved.zoomLevel === "number" && Number.isInteger(saved.zoomLevel)
            ? Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, saved.zoomLevel))
            : 0,
        checkForUpdates: saved.checkForUpdates !== false,
      };
    } catch {
      return { ...DEFAULTS };
    }
  }

  export function writeSettings(settings: Settings): void {
    writePref("settings", settings);
  }

  /** Applies the theme: data-theme on <html>, or none to follow the system. */
  export function applyTheme(theme: ThemeChoice): void {
    if (theme === "system") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = theme;
  }

  /** Applies the style: data-style on <html>, or none for black and white. */
  export function applyStyle(style: StyleChoice): void {
    if (style === "mono") delete document.documentElement.dataset.style;
    else document.documentElement.dataset.style = style;
  }

  const darkScheme = window.matchMedia("(prefers-color-scheme: dark)");
  let micaWanted: { on: boolean; theme: ThemeChoice } = { on: false, theme: "system" };
  let micaCall = 0;

  /**
   * Puts Mica behind the window, or takes it away, and resolves to whether it
   * is on. The window is transparent, so the chrome turns see-through
   * (data-mica on <html>) only once Windows says Mica took: on Windows 10 it
   * never does, and the app stays as it was. Turning Mica off makes the
   * chrome solid first, so the desktop never shows.
   */
  export async function applyMica(on: boolean, theme: ThemeChoice): Promise<boolean> {
    micaWanted = { on, theme };
    const call = ++micaCall;
    const dark = theme === "dark" || (theme === "system" && darkScheme.matches);
    if (!on) delete document.documentElement.dataset.mica;
    let applied = false;
    try {
      applied = await appWindow.setMica(on, dark);
    } catch {
      applied = false;
    }
    // A later call has the last word.
    if (call !== micaCall) return applied;
    if (applied) document.documentElement.dataset.mica = "";
    else delete document.documentElement.dataset.mica;
    return applied;
  }

  // The backdrop's tint follows Windows' light or dark when the theme does.
  darkScheme.addEventListener("change", () => {
    if (micaWanted.on && micaWanted.theme === "system") void applyMica(true, "system");
  });
</script>

<script lang="ts">
  import Button from "./Button.svelte";
  import Checkbox from "./Checkbox.svelte";
  import Combobox from "./Combobox.svelte";
  import Dialog from "./Dialog.svelte";
  import InfoBar from "./InfoBar.svelte";
  import Segmented from "./Segmented.svelte";
  import Setting from "./Setting.svelte";
  import Spacer from "./Spacer.svelte";
  import { errorTitle } from "../errors";
  import { asCoreError, ipc } from "../ipc";
  import { dataFolder, fromStore } from "../store";
  import type { CoreError, UpdateInfo } from "../types";

  interface Props {
    settings: Settings;
    onSave: (settings: Settings) => void;
    onClose: () => void;
    /** Check now found a newer version: the update dialog shows it. */
    onUpdateFound: (update: UpdateInfo) => void;
  }

  let { settings, onSave, onClose, onUpdateFound }: Props = $props();

  /** Why the data folder, the license, the source or the notices did not open. */
  let openError = $state<CoreError | null>(null);

  function opening(call: Promise<void>) {
    openError = null;
    call.catch((caught: unknown) => (openError = asCoreError(caught)));
  }

  // svelte-ignore state_referenced_locally
  let draft: Settings = $state({ ...settings });
  let version = $state("");
  // Without it the title is the name alone.
  void ipc
    .appVersion()
    .then((built) => (version = built))
    .catch(() => {});
  const numberFormat = new Intl.NumberFormat();

  /** What Check now last said, in the Updates hint. */
  let checked: string | null = $state(null);
  let checking = $state(false);

  async function checkNow() {
    checking = true;
    checked = "Checking…";
    try {
      const update = await ipc.checkUpdate();
      checked = update ? `Kemable ${update.version} is available.` : "This is the latest version.";
      if (update) onUpdateFound(update);
    } catch (caught) {
      const error = asCoreError(caught);
      checked = `${errorTitle(error)}: ${error.message}`;
    } finally {
      checking = false;
    }
  }

  // The theme, style and Mica show at once, so the choice can be judged; Cancel puts the old ones back.
  $effect(() => applyTheme(draft.theme));
  $effect(() => applyStyle(draft.style));
  $effect(() => void applyZoom(draft.zoomLevel));
  /** False once Windows has refused Mica: Windows 10 has none. */
  let micaWorks = $state(true);
  $effect(() => {
    const on = draft.mica;
    void applyMica(on, draft.theme).then((applied) => {
      if (on) micaWorks = applied;
    });
  });

  function cancel() {
    applyTheme(settings.theme);
    applyStyle(settings.style);
    void applyMica(settings.mica, settings.theme);
    applyZoom(settings.zoomLevel);
    onClose();
  }

  const THEMES: { value: ThemeChoice; label: string }[] = [
    { value: "system", label: "System" },
    { value: "light", label: "Light" },
    { value: "dark", label: "Dark" },
  ];
  const STYLES: { value: StyleChoice; label: string }[] = [
    { value: "mono", label: "Black and white" },
    { value: "orange", label: "Orange" },
  ];
  const MICA = [
    { value: false, label: "Off" },
    { value: true, label: "On" },
  ];
  const ROWS = [
    { value: false, label: "Default · 28 px" },
    { value: true, label: "Compact · 24 px" },
  ];
  const ZOOMS = Array.from({ length: ZOOM_MAX - ZOOM_MIN + 1 }, (_, index) => ZOOM_MIN + index).map((level) => ({
    value: level,
    label: level === 0 ? "100 % (default)" : `${zoomPercent(level)} %`,
  }));
  const CAPS = ROW_CAPS.map((cap) => ({ value: cap, label: cap === null ? "No limit" : `${numberFormat.format(cap)} rows` }));
</script>

<Dialog title="Settings" width={560} onClose={cancel} onsubmit={() => onSave({ ...draft })} bodyStyle="gap: 16px">
  <h3 class="pb-section-title">Appearance</h3>
  <Setting title="Theme" hint="System follows Windows light or dark.">
    <Segmented label="Theme" options={THEMES} value={draft.theme} onChange={(theme) => (draft.theme = theme)} />
  </Setting>
  <Setting title="Style" hint="The accent of buttons, tabs and the cell cursor.">
    <Segmented label="Style" options={STYLES} value={draft.style} onChange={(style) => (draft.style = style)} />
  </Setting>
  <Setting
    title="Mica background"
    hint={micaWorks ? "The Windows 11 material behind the toolbar and sidebar." : "This Windows cannot show Mica. It needs Windows 11."}
  >
    <Segmented label="Mica background" options={MICA} value={draft.mica} onChange={(mica) => (draft.mica = mica)} />
  </Setting>
  <Setting title="Zoom" hint="Ctrl+= and Ctrl+- anywhere, Ctrl+0 back to 100 %.">
    <Combobox label="Zoom" width={168} options={ZOOMS} value={draft.zoomLevel} onPick={(level) => (draft.zoomLevel = level)} />
  </Setting>

  <h3 class="pb-section-title">Grid</h3>
  <Setting title="Row height" hint="Compact fits more rows on the screen.">
    <Segmented label="Row height" options={ROWS} value={draft.compactRows} onChange={(compact) => (draft.compactRows = compact)} />
  </Setting>
  <Setting title="Row limit" hint="The most rows a result keeps. Ctrl+Alt+Enter runs with no limit.">
    <Combobox label="Row limit" width={168} placement="up-end" options={CAPS} value={draft.rowCap} onPick={(cap) => (draft.rowCap = cap)} />
  </Setting>

  <h3 class="pb-section-title">Running</h3>
  <Checkbox top bind:checked={draft.followCreatedDatabase}>
    <span>After <span class="pb-mono">CREATE DATABASE</span>, run the rest of the script in the new database</span>
  </Checkbox>

  <h3 class="pb-section-title">Updates</h3>
  {#if fromStore}
    <!-- The Store installed this copy and updates it (docs/decisions/0036-microsoft-store.md). -->
    <Setting
      title="New versions"
      hint={`${version ? `You have Kemable ${version}. ` : ""}The Microsoft Store installs new versions, as it does for its other apps.`}
    >
      <Button variant="secondary" size="sm" onclick={() => opening(ipc.openTerms("changelog"))}>What's new</Button>
    </Setting>
  {:else}
    <Setting
      title="New versions"
      hint={checked ?? `${version ? `You have Kemable ${version}. ` : ""}New versions come from Kemable's releases on GitHub, signed, and install in place.`}
    >
      <Button variant="secondary" size="sm" disabled={checking} onclick={() => void checkNow()}>Check now</Button>
    </Setting>
    <Checkbox top bind:checked={draft.checkForUpdates}>
      <span
        >Check for a new version when Kemable opens. The check reads one file from GitHub and sends nothing about you or your
        databases; GitHub sees your IP address, as it does for any download.</span
      >
    </Checkbox>
  {/if}

  {#if dataFolder}
    <h3 class="pb-section-title">Data</h3>
    <Setting
      title="Data folder"
      hint={`${dataFolder.besideApp ? "Beside the app, where it was installed" : "In your Windows profile"}: ${dataFolder.path}. Passwords stay in Windows Credential Manager.`}
    >
      <Button variant="secondary" size="sm" icon="folder" onclick={() => opening(ipc.openDataFolder())}>Open</Button>
    </Setting>
  {/if}

  <h3 class="pb-section-title">About</h3>
  <Setting
    title={version ? `Kemable ${version}` : "Kemable"}
    hint="Free software under the GNU Affero General Public License, version 3 only, whose text is installed with the app. Copyright (C) 2026 SoleBuilt."
  >
    <Button variant="secondary" size="sm" icon="file" onclick={() => opening(ipc.openAbout("license"))}>License</Button>
  </Setting>
  <Setting title="Source code" hint="The code this app is built from, on GitHub: yours to read, build, change and share under the license.">
    <Button variant="secondary" size="sm" onclick={() => opening(ipc.openAbout("source"))}>Open</Button>
  </Setting>
  <Setting title="Third-party notices" hint="The libraries and fonts inside Kemable, and their licenses.">
    <Button variant="secondary" size="sm" icon="file" onclick={() => opening(ipc.openAbout("notices"))}>Open</Button>
  </Setting>

  {#if openError}
    <InfoBar tone="danger" title={`Not opened: ${errorTitle(openError)}`} message={openError.message} onDismiss={() => (openError = null)} />
  {/if}

  {#snippet footer()}
    <Spacer />
    <Button variant="ghost" onclick={cancel}>Cancel</Button>
    <Button variant="primary" type="submit">Save</Button>
  {/snippet}
</Dialog>
