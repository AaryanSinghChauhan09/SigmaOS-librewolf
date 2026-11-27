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
