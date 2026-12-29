# Changelog

All notable changes to **AetherPlay** are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Rust unit tests covering `AppConfig` sanitization/round-trip, `MediaStore` resume margins & pin ordering, natural episode sorting, and stream URL validation (`9 passed`).
- Strict `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` gates in CI.
- `SHA256SUMS.txt` checksum generation in release workflow and weekly Dependabot updates.

## [1.1.0] - 2026-12-27

### Added
- Unowned `WS_POPUP` D3D11 video surface pipeline, Audio Studio view, Mini Player, 5-band RBJ parametric EQ with 200% boost + soft-knee limiter, and 7-tab Settings Inspector.
- Updated Windows x64 Inno Setup installer (`AetherPlay-Setup-1.1.0.exe`).

## [1.0.0] - 2026-12-03

### Added
- Initial release of AetherPlay native Windows 11 media player (Tauri v2 + Rust + Svelte 5 + libmpv D3D11VA).
