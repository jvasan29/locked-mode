# Locked Mode

Locked Mode is a Windows focus blocker for strict, time-bounded sessions. It keeps selected desktop applications and websites unavailable until the chosen deadline, stores everything locally, and deliberately provides no pause or early-stop command.

> **Development preview:** application enforcement works through the Windows service, but this repository does not yet publish a signed installer. Browser-store packages, full Microsoft Store app discovery, signed-app identity, and physical ARM64 release testing remain release gates.

The current name and package identity are provisional. Freeze the public brand before publishing signed installers or browser-store listings.

## Start here

- [Installation and user guide](docs/USER_GUIDE.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Threat model and bypass limitations](docs/THREAT_MODEL.md)
- [Privacy policy](PRIVACY.md)
- [Contributing](CONTRIBUTING.md)

## What is implemented

- Tauri 2 + React + TypeScript desktop application with onboarding, dashboard, block lists, schedules, activity, and settings.
- Focused-dark and accessible light themes using bundled Plus Jakarta Sans and Lucide icons.
- SQLite-backed Rust engine with immutable session snapshots, 1–24 hour validation, reusable profiles, scheduled-session materialization, and 30-day activity retention.
- LocalSystem-compatible Windows service that restores rules after reboot, watches running processes, and terminates matching relaunches.
- Normal uninstall refusal during an active strict session.
- Chrome/Edge and Firefox Manifest V3 builds with open-tab selection, native messaging, declarative rules, existing-tab redirect, and a no-bypass countdown page.
- Browser-safe development fallback for reviewing the complete UI before installing native components.

## Quick development setup

Prerequisites: Node.js 20+, pnpm 10+, and a current Rust MSVC toolchain.

```powershell
pnpm install
pnpm dev
```

Open <http://127.0.0.1:1420>. The browser preview uses local browser storage and seeded application examples. It is for UI review and does not terminate real processes.

To build the service helpers and run the native Tauri application:

```powershell
pnpm native:dev
```

The native app discovers running executables and writes its database to `%ProgramData%\LockedMode`. On first launch, open **Settings → Install engine** and approve the Windows administrator prompt. Strict-session controls remain disabled until the service reports that it is running. See the [user guide](docs/USER_GUIDE.md) for the complete setup, browser-extension steps, usage, and troubleshooting.

## Install a preview release

Download the latest Windows setup executable from [GitHub Releases](https://github.com/jvasan29/locked-mode/releases). The per-machine installer requests administrator access and installs both the desktop app and enforcement service. Preview installers are currently unsigned, so Windows SmartScreen may show an unknown-publisher warning. Browser extensions still require the manual development setup below.

## Browser-extension development

Build extension bundles:

```powershell
pnpm extension:build
```

Load `extensions/browser/dist/chrome` as an unpacked extension in Chrome or Edge, or load `extensions/browser/dist/firefox/manifest.json` temporarily in Firefox. For Chrome/Edge, copy the generated extension ID.

Then run an elevated PowerShell window if you also need native messaging:

```powershell
.\scripts\install-dev.ps1 -ChromeExtensionId "YOUR_EXTENSION_ID"
```

This builds and installs the LocalSystem service, applies data-directory ACLs, installs the native bridge, and registers browser native-messaging manifests. Do not run it while a strict session is active. The uninstall script refuses while a strict session is active.

## Verify

```powershell
pnpm check
pnpm build
cargo test --workspace
```

The first optimized Tauri/NSIS build can take several minutes:

```powershell
pnpm tauri build
```

## Safety and limitations

- Save work before starting: selected applications are terminated without an extra countdown.
- Locked Mode never targets critical Windows, shell, security, or accessibility processes.
- Website rules apply only in Chrome, Edge, and Firefox profiles where the extension is installed and permitted in private browsing.
- Windows administrators can still bypass personal-focus software using service controls, forced removal, Safe Mode, offline changes, or browser-extension removal.
- Protected processes, drivers, Windows services, and applications whose identity cannot be safely established are intentionally unsupported.

See [architecture](docs/ARCHITECTURE.md), [threat model](docs/THREAT_MODEL.md), and [privacy policy](PRIVACY.md).

## License

GPL-3.0-only.
