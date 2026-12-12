// `pnpm msix`: Kemable's package for the Microsoft Store (docs/decisions/0036-microsoft-store.md).
// Builds the release app with no installer, lays it out with its notices, its icons and
// msix/AppxManifest.xml (the version from tauri.conf.json, as MAJOR.MINOR.PATCH.0), and packs it
// with the Windows SDK's makeappx into target/msix/, after makepri has indexed the icons' sizes
// (msix/Assets/, drawn by `pnpm msix:icons`) into resources.pri. The package is not signed: the Store signs
// what it accepts. `--no-build` packs the app the last build left in target/release. Beside the
// package goes the text for the listing's "What's new", from docs/releases.
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "..", "..");
const config = JSON.parse(readFileSync(join(app, "src-tauri", "tauri.conf.json"), "utf8"));
const version = `${config.version.split("-")[0]}.0`;

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { stdio: "inherit", ...options });
  if (result.status !== 0) {
    // A tool run with its output piped says why only here.
    if (result.stdout) process.stderr.write(result.stdout);
    console.error(`msix: ${command} failed`);
    process.exit(result.status ?? 1);
  }
}

/** The newest copy of a Windows SDK tool, makeappx.exe or makepri.exe. */
function sdk(tool) {
  const bin = "C:\\Program Files (x86)\\Windows Kits\\10\\bin";
  const versions = existsSync(bin) ? readdirSync(bin).filter((name) => /^10\.\d+\.\d+\.\d+$/.test(name)) : [];
  const byVersion = (a, b) => a.split(".").map(Number).reduce((order, part, i) => order || part - Number(b.split(".")[i]), 0);
  for (const sdk of versions.sort(byVersion).reverse()) {
    const path = join(bin, sdk, "x64", tool);
    if (existsSync(path)) return path;
  }
  console.error(`msix: ${tool} not found; install the Windows SDK (winget install Microsoft.WindowsSDK.10.0.26100)`);
  process.exit(1);
}

if (!process.argv.includes("--no-build")) {
  run(process.execPath, [join(app, "scripts", "tauri.mjs"), "build", "--no-bundle"], { cwd: app });
}

const exe = join(root, "target", "release", "kemable-windows.exe");
if (!existsSync(exe)) {
  console.error(`msix: ${exe} is missing; run without --no-build`);
  process.exit(1);
}

const out = join(root, "target", "msix");
const stage = join(out, "stage");
rmSync(stage, { recursive: true, force: true });
mkdirSync(join(stage, "Assets"), { recursive: true });

copyFileSync(exe, join(stage, "kemable-windows.exe"));
// The files Settings › About opens, where the installer puts them (tauri.conf.json, bundle.resources).
copyFileSync(join(app, "THIRD-PARTY-NOTICES.md"), join(stage, "THIRD-PARTY-NOTICES.md"));
copyFileSync(join(root, "LICENSE"), join(stage, "LICENSE.txt"));
for (const icon of readdirSync(join(app, "msix", "Assets"))) {
  copyFileSync(join(app, "msix", "Assets", icon), join(stage, "Assets", icon));
}
const manifest = readFileSync(join(app, "msix", "AppxManifest.xml"), "utf8").replaceAll("{VERSION}", version);
writeFileSync(join(stage, "AppxManifest.xml"), manifest);

// resources.pri tells Windows which file is each icon at each scale and size, so a tile or the
// taskbar picks the one drawn for it instead of scaling one.
const priconfig = join(out, "priconfig.xml");
run(sdk("makepri.exe"), ["createconfig", "/cf", priconfig, "/dq", "en-US", "/pv", "10.0.0", "/o"], { stdio: "pipe", encoding: "utf8" });
// The default config splits each scale into its own .pri for resource packs in a bundle; one .msix
// keeps them all in resources.pri.
writeFileSync(priconfig, readFileSync(priconfig, "utf8").replace(/<packaging>[\s\S]*?<\/packaging>\s*/, ""));
run(sdk("makepri.exe"), ["new", "/pr", stage, "/cf", priconfig, "/mn", join(stage, "AppxManifest.xml"), "/of", join(stage, "resources.pri"), "/o"], { stdio: "pipe", encoding: "utf8" });

const msix = join(out, `Kemable_${version}_x64.msix`);
run(sdk("makeappx.exe"), ["pack", "/o", "/d", stage, "/p", msix]);
console.log(`msix: ${msix}`);

// The listing's "What's new in this version" (Partner Center, Store listings), from the notes the
// GitHub release and the site's /changelog also show, without the front matter. The Store takes
// plain text of at most 1,500 characters.
const notes = join(root, "docs", "releases", `${config.version}.md`);
if (existsSync(notes)) {
  const text = readFileSync(notes, "utf8").replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n/, "").trim();
  const whatsNew = join(out, `whats-new-${version}.txt`);
  writeFileSync(whatsNew, `${text}\n`);
  console.log(`msix: ${whatsNew}${text.length > 1500 ? ` is ${text.length} characters; the Store takes 1,500` : ""}`);
} else {
  console.warn(`msix: docs/releases/${config.version}.md is missing: write what changed there before submitting`);
}
