# Threat model

## Goal

Locked Mode resists ordinary attempts by the same user to close the UI, relaunch a blocked program, reboot, or revisit a selected site before a known deadline.

## Trusted boundary

- The Windows service, ProgramData database ACL, native bridge, signed release artifacts, and browser-store extension IDs are trusted.
- The React UI and website contents are untrusted inputs and cannot mutate an active session.

## Defended actions

- Closing or crashing the UI.
- Reopening an exact-path or matching-hash desktop program.
- Rebooting or sleeping during an active session.
- Navigating to a blocked root domain or subdomain in a configured browser profile.
- Running the normal uninstaller while a session is active.

## Explicitly out of scope

- A local administrator stopping services, altering files offline, changing system time across a reboot, or booting Safe Mode.
- Disabling or removing an extension, creating an unconfigured browser profile, or using an unsupported browser.
- Kernel-mode tampering, protected processes, drivers, Windows services, virtual machines, or remote machines.
- Malware resistance, parental control, enterprise device management, or forensic-grade audit logging.

The service fails open if authoritative state cannot be parsed or validated. A personal focus tool must not risk making Windows unusable.
