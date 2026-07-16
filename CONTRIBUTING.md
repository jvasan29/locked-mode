# Contributing

1. Create a focused branch from `main`.
2. Run `pnpm check`, `pnpm build`, `cargo fmt --all -- --check`, and `cargo test --workspace`.
3. Include tests for session validation, identity matching, schedule/timezone behavior, or domain boundaries when changing enforcement logic.
4. Never add telemetry, remote rule storage, early-stop commands, or new protected-process targets without an explicit design and threat-model review.
5. Keep UI controls keyboard accessible, retain visible focus indicators, and respect reduced-motion preferences.

Contributions are accepted under GPL-3.0-only.
