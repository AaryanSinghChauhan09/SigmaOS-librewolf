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

## See Also

Related SigmaOS **browser** repositories:

- [SigmaOS-brave](../SigmaOS-brave/README.md) — Brave browser integration and launcher profile manager in Rust
- [SigmaOS-chromium](../SigmaOS-chromium/README.md) — Chromium browser profile and policy management for SigmaOS
- [SigmaOS-firefox](../SigmaOS-firefox/README.md) — Firefox profile and extension manager in Rust
- [SigmaOS-waterfox](../SigmaOS-waterfox/README.md) — Waterfox hardened profile manager in Rust
- [SigmaOS-zen-browser](../SigmaOS-zen-browser/README.md) — Zen Browser workspace, theme, and profile integration in Rust
