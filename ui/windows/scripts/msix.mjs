// `pnpm msix`: Kemable's package for the Microsoft Store (docs/decisions/0036-microsoft-store.md).
// Builds the release app with no installer, lays it out with its notices, its icons and
// msix/AppxManifest.xml (the version from tauri.conf.json, as MAJOR.MINOR.PATCH.0), and packs it
// with the Windows SDK's makeappx into target/msix/. The package is not signed: the Store signs
// what it accepts. `--no-build` packs the app the last build left in target/release.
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
    console.error(`msix: ${command} failed`);
    process.exit(result.status ?? 1);
  }
}

/** The newest makeappx.exe of the installed Windows SDKs. */
function makeappx() {
  const bin = "C:\\Program Files (x86)\\Windows Kits\\10\\bin";
  const versions = existsSync(bin) ? readdirSync(bin).filter((name) => /^10\.\d+\.\d+\.\d+$/.test(name)) : [];
  const byVersion = (a, b) => a.split(".").map(Number).reduce((order, part, i) => order || part - Number(b.split(".")[i]), 0);
  for (const sdk of versions.sort(byVersion).reverse()) {
    const tool = join(bin, sdk, "x64", "makeappx.exe");
    if (existsSync(tool)) return tool;
  }
  console.error("msix: makeappx.exe not found; install the Windows SDK (winget install Microsoft.WindowsSDK.10.0.26100)");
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
for (const icon of ["StoreLogo.png", "Square44x44Logo.png", "Square150x150Logo.png"]) {
  copyFileSync(join(app, "src-tauri", "icons", icon), join(stage, "Assets", icon));
}
const manifest = readFileSync(join(app, "msix", "AppxManifest.xml"), "utf8").replaceAll("{VERSION}", version);
writeFileSync(join(stage, "AppxManifest.xml"), manifest);

const msix = join(out, `Kemable_${version}_x64.msix`);
run(makeappx(), ["pack", "/o", "/d", stage, "/p", msix]);
console.log(`msix: ${msix}`);
