# SigmaOS-librewolf

LibreWolf hardened Firefox profile manager and privacy policy auditor in Rust for SigmaOS.

## Features

- Hardening presets (`Standard`, `Strict`, `Paranoid`)
- `librewolf.overrides.cfg` generation with privacy & anti-fingerprinting preferences
- Security audit checks for WebGL, ResistFingerprinting, telemetry, and clipboard events

## Usage

```bash
cargo run -- overrides strict
cargo test
```

## License

GPL-3.0-or-later

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **browser** repositories:

- [SigmaOS-brave](https://github.com/AaryanSinghChauhan09/SigmaOS-brave) — Brave browser integration and launcher profile manager in Rust
- [SigmaOS-chromium](https://github.com/AaryanSinghChauhan09/SigmaOS-chromium) — Chromium browser profile and policy management for SigmaOS
- [SigmaOS-firefox](https://github.com/AaryanSinghChauhan09/SigmaOS-firefox) — Firefox profile and extension manager in Rust
- [SigmaOS-waterfox](https://github.com/AaryanSinghChauhan09/SigmaOS-waterfox) — Waterfox hardened profile manager in Rust
- [SigmaOS-zen-browser](https://github.com/AaryanSinghChauhan09/SigmaOS-zen-browser) — Zen Browser workspace, theme, and profile integration in Rust
