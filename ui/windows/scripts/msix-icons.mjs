// `pnpm msix:icons`: the Store package's icons, drawn into msix/Assets/ from the app's SVGs at each
// size Windows asks for, so no tile or taskbar icon is a scaled bitmap. Each size uses the drawing
// made for it (AGENTS.md, assets/): app-icon-16.svg up to 16 px, app-icon-32.svg up to 64 px,
// app-icon.svg above. Run it again when the icon changes, and commit the PNGs. It draws with the
// installed Chrome or Edge, headless; `pnpm msix` indexes the files with makepri.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const app = fileURLToPath(new URL("..", import.meta.url));
const out = join(app, "msix", "Assets");

const browser = [
  "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
  "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
].find(existsSync);
if (!browser) {
  console.error("msix-icons: install Chrome or Edge to draw the icons");
  process.exit(1);
}

/** Windows' scales for a logo: 100, 125, 150, 200 and 400 percent of its size. */
const scales = (name, size) =>
  [100, 125, 150, 200, 400].map((scale) => [`${name}.scale-${scale}.png`, Math.round((size * scale) / 100)]);

/** The taskbar, Start and Alt+Tab draw Square44x44Logo at these pixel sizes; unplated, on no tile. */
const targets = [16, 24, 32, 48, 256].flatMap((size) => [
  [`Square44x44Logo.targetsize-${size}.png`, size],
  [`Square44x44Logo.targetsize-${size}_altform-unplated.png`, size],
]);

const files = [
  ...scales("StoreLogo", 50),
  ...scales("Square44x44Logo", 44),
  ...scales("Square150x150Logo", 150),
  ...targets,
];

const source = (size) => join(app, "assets", size <= 16 ? "app-icon-16.svg" : size <= 64 ? "app-icon-32.svg" : "app-icon.svg");

const work = mkdtempSync(join(tmpdir(), "kemable-icons-"));
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });

for (const [name, size] of files) {
  const svg = readFileSync(source(size), "utf8");
  const page = join(work, `${size}.html`);
  writeFileSync(
    page,
    `<!doctype html><style>html,body{margin:0;background:transparent}svg{display:block;width:${size}px;height:${size}px}</style>${svg}`,
  );
  const png = join(out, name);
  const result = spawnSync(
    browser,
    [
      "--headless=new",
      "--disable-gpu",
      "--hide-scrollbars",
      "--force-device-scale-factor=1",
      "--default-background-color=00000000",
      `--window-size=${size},${size}`,
      `--screenshot=${png}`,
      `file:///${page.replaceAll("\\", "/")}`,
    ],
    { stdio: "ignore" },
  );
  if (result.status !== 0 || !existsSync(png)) {
    console.error(`msix-icons: drawing ${name} failed`);
    process.exit(1);
  }
}

rmSync(work, { recursive: true, force: true });
console.log(`msix-icons: ${readdirSync(out).length} icons in ${out}`);
