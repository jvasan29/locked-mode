# Locked Mode installation and user guide

Locked Mode is currently an unsigned Windows preview. It can enforce strict application sessions on the machine where its Windows service is installed. Browser extensions still use a manual development setup until their store IDs are reserved.

## Install the preview

1. Open the [GitHub Releases page](https://github.com/jvasan29/locked-mode/releases).
2. Download the latest `x64-setup.exe` file.
3. Run it and approve the Windows administrator prompt.
4. If SmartScreen appears, review the publisher warning and continue only if the file came from the official repository.
5. Open Locked Mode and confirm the enforcement engine reports **Ready**.

The installer includes and starts the enforcement service automatically. It is not code-signed yet, so this preview is not a production-trust release.

## Before you start

Locked Mode closes selected applications immediately when a session begins. Save your work first. An active strict session has no pause, stop, shorten, or delete control and continues after the desktop window closes.

You need:

- Windows 10 22H2 or Windows 11.
- Git.
- Node.js 20 or newer and pnpm 10.
- The stable Rust MSVC toolchain.
- Visual Studio Build Tools with **Desktop development with C++**.
- Microsoft Edge WebView2 Runtime, normally included with current Windows versions.

The development build has been exercised on Windows x64. Windows 11 ARM64 is an intended release target but still requires physical release testing.

## Build from source

Open PowerShell and run:

```powershell
git clone https://github.com/jvasan29/locked-mode.git
cd locked-mode
corepack enable
pnpm install
pnpm native:dev
```

The first Rust build can take several minutes. Keep the terminal open while using the development application.

The browser-only preview is available with `pnpm dev`, but it cannot block real programs. Real enforcement requires `pnpm native:dev` and the Windows service.

## Install the enforcement engine

1. In Locked Mode, open **Settings**.
2. Select **Install engine**.
3. Approve the Windows administrator prompt.
4. Wait for the engine status to change to **Ready**.

The desktop interface stays unelevated. Only the background enforcement service runs as LocalSystem. Rules and activity remain in `%ProgramData%\LockedMode`.

## Block an application

1. Open the application you want to select so Locked Mode can discover its running executable.
2. Open **Block lists** and create a list.
3. Select the application and save the list.
4. Return to **Dashboard**, choose the list, and choose a duration.
5. Review the exact targets and end time.
6. Enable the confirmation acknowledging that the session cannot be stopped, then start it.

The selected application closes immediately and normal relaunches are terminated until the deadline. Merely adding an application to a block list does not activate blocking; a timer or scheduled occurrence must be active.

If an application updates to a new executable folder, create or update a future block list using the newly running version. Active session snapshots remain immutable.

## Configure website blocking

Website enforcement is a development workflow until the extensions have store listing IDs.

Build the extensions:

```powershell
pnpm extension:build
```

For Chrome or Edge:

1. Open `chrome://extensions` or `edge://extensions`.
2. Enable **Developer mode**.
3. Select **Load unpacked** and choose `extensions/browser/dist/chrome`.
4. Copy the generated extension ID.
5. If private browsing must be covered, enable the extension for Incognito/InPrivate.

For Firefox development:

1. Open `about:debugging#/runtime/this-firefox`.
2. Select **Load Temporary Add-on**.
3. Choose `extensions/browser/dist/firefox/manifest.json`.
4. Enable private-window access if required.

To register the native bridge, open PowerShell as Administrator and run the applicable command:

```powershell
.\scripts\install-dev.ps1 -ChromeExtensionId "YOUR_CHROME_ID"
```

```powershell
.\scripts\install-dev.ps1 -EdgeExtensionId "YOUR_EDGE_ID"
```

If both browsers are configured, supply both parameters. Only Chrome, Edge, and Firefox profiles containing the extension are covered. Other browsers and unconfigured profiles remain accessible.

## Schedules

- A timer starts immediately.
- A one-off schedule starts at a future date and time.
- A weekly schedule repeats on selected weekdays in its configured timezone.
- Each occurrence must last from 1 minute to 24 hours.
- Future schedules can be edited or deleted. Once an occurrence activates, its session snapshot is immutable.

Sleep time counts toward the deadline. If Windows wakes during an active window, enforcement resumes until the original end time.

## Troubleshooting

### The window says the engine is unavailable

Open **Settings → Install engine** and approve the administrator prompt. Check the service from PowerShell:

```powershell
sc.exe query LockedModeEngine
```

Its state should be `RUNNING`.

### An application still opens

- Confirm the dashboard shows an active session, not only a saved block list.
- Confirm the enforcement engine says **Ready**.
- Confirm the application appears in the active session target review.
- For self-updating applications, wait for the current session to expire, reopen the updated application, and select its new executable in a future list.
- Protected Windows, security, accessibility, service, driver, and shell processes are intentionally excluded.

### The desktop app appears frozen during development

Wait for the Rust compilation in the terminal to finish. If no compilation is running, close the development window and run `pnpm native:dev` again.

### A website is not blocked

- Confirm the extension is installed in that exact browser profile.
- Confirm private-window permission is enabled when testing privately.
- Confirm the native host was registered with the extension ID generated by the browser.
- Unsupported browsers are outside the current version.

## Verification commands

Contributors should run:

```powershell
pnpm check
pnpm build
cargo fmt --all -- --check
cargo test --workspace
```

## Uninstall the development components

An active strict session must expire before normal uninstallation. Then open PowerShell as Administrator from the repository and run:

```powershell
.\scripts\uninstall-dev.ps1
```

Local activity data is intentionally preserved under `%ProgramData%\LockedMode`.

## Security boundary

Locked Mode is a personal focus tool, not parental control or enterprise device management. A Windows administrator can bypass it with service control, Safe Mode, offline file changes, forced removal, or extension removal. See the [threat model](THREAT_MODEL.md) for the full boundary.
