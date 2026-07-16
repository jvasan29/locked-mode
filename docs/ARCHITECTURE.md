# Architecture

Locked Mode is split into trust boundaries rather than running elevated UI code.

## Components

- **Desktop client:** unelevated Tauri/React application responsible for discovery, configuration, confirmation, and status display.
- **Core engine:** shared Rust models, validation, SQLite migrations, immutable session insertion, schedule materialization, and activity retention.
- **Windows service:** LocalSystem process that reloads authoritative state independently of the UI and reconciles blocked processes every 750 ms.
- **Native bridge:** small stdio host implementing the browser native-messaging framing protocol. It exposes only active website rules and selected-domain handoff.
- **Browser extension:** Manifest V3 extension that reads open-tab metadata only on request and applies persistent declarative rules in each configured profile.

## Data flow

1. The desktop app saves profiles and future schedules locally.
2. Starting a session writes an immutable target snapshot and immediately terminates selected running apps.
3. The service reloads active sessions from `%ProgramData%\LockedMode\locked-mode.db`, materializes due schedules, and terminates matching relaunches.
4. Extensions poll the native bridge for active site targets and store dynamic blocking rules locally, so UI closure does not remove them.
5. Expiry is determined by the stored UTC deadline. There is no stop, pause, shorten, or active-session deletion interface.

## Identity

The public contract supports Package Family Name, Authenticode publisher/product identity, and canonical path plus SHA-256. The current discovery implementation matches general desktop processes by canonical path and supports a same-filename hash fallback when a hash is present. Hash enrichment, Store package discovery, and full Authenticode identity must pass the release gate before the app claims universal application coverage.

## Release boundary

Development scripts perform service and native-host registration. Public NSIS packaging must embed those steps, replace development browser IDs with reserved store IDs, code-sign every executable and installer, and verify uninstall refusal before publication.
