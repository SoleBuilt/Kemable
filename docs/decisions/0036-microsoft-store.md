# 0036: The Microsoft Store installs Kemable from an MSIX package; the same app knows it and leaves updates to the Store

- **Status**: Accepted
- **Date**: 2026-12-10
- **Amends**: `docs/decisions/0019-data-folder.md` (where a Store install keeps its data), `docs/decisions/0028-updates.md` (a Store install does not update itself). Decided with the user on 2026-12-10.

## Context

The GitHub installer carries no Windows code-signing certificate, so SmartScreen warns on the first install ("Windows protected your PC"). A certificate costs every year and still needs reputation before the warning goes. The Microsoft Store signs what it accepts and installs it with no warning, and the user has reserved Kemable there (Partner Center, product `9P243QCM9PZC`).

What shapes it:

- The Store takes a desktop app as an MSIX package, which it signs itself, or as an installer signed with a certificate, which is what is missing. So: MSIX.
- A package's folder (`C:\Program Files\WindowsApps\<package>`) is read-only, so ADR 0019's `data` beside the exe cannot be made there.
- A packaged app's writes to `%APPDATA%` go to a copy Windows keeps for the package. The app reads its own writes, but Explorer, which Settings › Data opens, shows the real folder: empty.
- The Store updates the apps it installs. An installer from GitHub run over a package would leave two installs, and the Store's policies forbid an app updating itself outside the Store.
- One exe for both is simpler to build, test and release than two.

## Decision

- **One app, two ways in.** `pnpm msix` (`ui/windows/scripts/msix.mjs`) builds the release app with no installer, lays it out with its notices, its icons and `ui/windows/msix/AppxManifest.xml`, and packs it with the Windows SDK's `makeappx` into `target/msix/Kemable_<version>.0_x64.msix`, unsigned: the Store signs it. The version is `tauri.conf.json`'s with `.0` after it, as the Store requires. The GitHub installer stays as it is, for PCs without the Store.
- **The manifest holds Partner Center's identity** (Product identity: `SoleBuilt.KemableSoleBuilt`, its publisher `CN=…`, `SoleBuilt`) and the reserved name, `Kemable (SoleBuilt)`, as the package's display name, since the Store refuses a package whose name it did not reserve. The Start menu and the taskbar show `Kemable` (`uap:VisualElements`): the product's name, not the listing's. `runFullTrust`: Kemable runs as the user, as it does from the installer.
- **The app knows a Store install by where it runs**: an exe in `WindowsApps\<name>_<version>_<arch>_<resource>_<publisher id>` (`data::package_family`), with no Windows call (the workspace allows no `unsafe`). The family, `<name>_<publisher id>`, names its folders.
- **A Store install keeps its data in `%USERPROFILE%\.kemable`**: everything ADR 0019 lists, `known_hosts` included (`DataFolder::in_package`). A package's writes under `%APPDATA%` and `%LOCALAPPDATA%` go to a copy Windows keeps for it, and its own folder (`%LOCALAPPDATA%\Packages\SoleBuilt.KemableSoleBuilt_<publisher id>\LocalState`) has a name nobody finds; the rest of the profile is written as it is. The folder is each Windows user's own and outlives the app, as an install from GitHub keeps its data. The WebView's files are a cache and stay in the package's `LocalCache`, removed with the app. With no `USERPROFILE`, `LocalState` holds everything. `DataFolder.store` tells the UI. Decided with the user on 2026-12-10.
- **A Store install does not update itself.** The launch check is not made; `check_update` and `install_update` refuse (`unsupported`); Settings › Updates shows only the version and says the Store installs new versions.
- **The Store's update waits for Kemable to close** (`uap17:UpdateWhileInUse` set to `defer`, Windows 11 24H2 and later): it never stops a query, a Live tab or table edits. Older Windows ignores the setting; there the Store may close the app to update it, which asks it to close as any close does, and a query page is never more than the last 0.4 s of typing behind on disk. Each package's version is higher than the last, and its fourth number is `0`, which the Store keeps for itself.
- **The website leads to the Store** once `STORE_ID` is set in `site/src/links.ts`; GitHub's installer stays linked as the other way.

## Consequences

- A release adds `pnpm msix` and an upload of the `.msix` to Partner Center beside the GitHub release. The Store's review takes from hours to days, so a Store install receives a fix later than a GitHub one; a critical fix (ADR 0028) reaches it only through the Store.
- Moving from a GitHub install to the Store's starts empty: the two keep different folders. Saved connections can be copied by hand from `data` to `.kemable`; passwords in Credential Manager are shared, since both are the same Windows user.
- Uninstalling the Store's copy keeps `%USERPROFILE%\.kemable`, as the GitHub installer keeps `data` unless asked (ADR 0019); deleting the folder by hand removes it. The app cannot ask at uninstall: a package runs nothing then.
- A Store install has no notice of what a new version brings. Settings › Updates' **What's new** opens the site's `/changelog`, and `pnpm msix` writes the listing's "What's new in this version" (`target/msix/whats-new-<version>.txt`), both from `docs/releases/<version>.md` (ADR 0037).
- The package's icons are drawn from the app's SVGs at every scale and taskbar size, unplated ones included (`pnpm msix:icons`, into `ui/windows/msix/Assets/`), and `makepri` indexes them into `resources.pri`, so Windows picks the one drawn for each place instead of scaling one. File associations (`.sql`, `.db`) and a wide tile are left for later.
- WebView2 is not installed by the package. Windows 11 has it and most Windows 10 PCs do; without it the app says so at launch (ADR 0019).

## Alternatives considered

- **A code-signing certificate for the NSIS installer.** Removes the warning for GitHub downloads too, but costs every year, needs a hardware key or a cloud signing service in CI, and SmartScreen still warns until the certificate earns reputation.
- **The Store's "MSI or EXE" listing.** Keeps one installer, but the Store requires it signed with a certificate: the same cost.
- **A separate Store build** with the updater compiled out. Two exes to test, for what one check of the exe's folder does.
- **Keeping `%APPDATA%` and turning virtualization off** (`unvirtualizedResources`, with `%LOCALAPPDATA%\Kemable` as the folder). The name the user wanted, but a restricted capability Microsoft means for games and reviews under strict criteria, so the submission could be refused.
- **The package's own `LocalState`.** What Microsoft advises, and removed with the app, but its name (`SoleBuilt.KemableSoleBuilt_<publisher id>`) is fixed by Partner Center and nobody finds it.
