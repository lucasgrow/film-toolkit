# Changelog

All notable changes to this project will be documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versioning: [SemVer](https://semver.org/).

## [Unreleased]

### Added
- Cargo workspace scaffold with 4 crates (`filmkit`, `filmkit-core`, `filmkit-ffmpeg`, `filmkit-ai`)
- MIT license
- Pinned Rust toolchain 1.85.0 (MSRV for edition 2024)

### Changed
- Toolchain pinned to 1.85.0 instead of PRD-specified 1.82.0 — edition 2024 requires ≥ 1.85. See `docs/decisions.md`.
