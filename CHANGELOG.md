# Changelog

All notable changes to this project will be documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versioning: [SemVer](https://semver.org/).

## [Unreleased]

### Added
- `filmkit edit` subcommand: compute an Edit Decision List (`edl.json`) from a `words.json` by detecting filler words and silence gaps. Conservative-by-default filler tiers per language (EN, PT) with `--aggressive` opt-in for speech crutches; `--fillers-file` for full override; `--report` for a one-line summary. Pure CPU-bound, no FFmpeg, no network.
- `filmkit edit-apply` subcommand: splice an EDL onto a `project.json` by replacing one `ClipLayer` with N keep-range clips (each with `src_in`/`src_out`), packing them onto a continuous canvas timeline. Auto-bumps `canvas.duration` when needed. `--clip-id`, `--track`, `--strict-source`, `--dry-run`. Other layers untouched (manual resync).
- Contract 9 (`EdlFile`) — `keep_ranges` (load-bearing) plus `cut_ranges` (informative, with `CutReason` per cut).
- New chapter [Editing](docs/src/editing.md) and new pre-commit doc rule mapping `crates/filmkit-core/src/edit/` and `crates/filmkit/src/commands/edit.rs` to the chapter.
- Phase 7 PRD addendum at `docs/plans/2026-04-28-filmkit-edit-prd.md`.
- Phase 8 PRD addendum at `docs/plans/2026-04-28-filmkit-edit-apply-prd.md`.

## [0.1.0] — 2026-04-22

### Added
- Cargo workspace scaffold with 4 crates (`filmkit`, `filmkit-core`, `filmkit-ffmpeg`, `filmkit-ai`).
- `project.json` schema v1.0 with 5 polymorphic layer types (clip, text, subtitles, audio, color).
- Template system with `$slot.X` scalar substitution and `$for_each` array expansion.
- CLI subcommands: `new`, `render`, `compile`, `add-clip`, `add-text`, `add-audio`, `add-subtitles`, `transcribe`, `kinetic`.
- Learn From Christ template (`templates/lfc-short.json`) resolvable by name.
- Kinetic caption ASS builder with three presets (`lfc`, `tiktok`, `minimal`).
- Markdown emphasis extraction (`filmkit kinetic --from-markdown`).
- Groq Whisper integration for word-level transcription (`filmkit transcribe`).
- TTY + JSON (NDJSON) output modes with auto-detection.
- Stable error codes + exit codes (PRD Contract 6/7).
- L1/L2/L3 test coverage baseline; L4 visual regression feature-gated (`--features visual`).
- GitHub Actions: CI (fmt/clippy/test/build), release (cargo-dist), docs (mdbook → Pages), visual (nightly).
- MIT license.
- Pinned Rust toolchain 1.85.0 (MSRV for edition 2024).

### Changed
- Toolchain pinned to `1.85.0` instead of PRD-specified `1.82.0` — edition 2024 requires ≥ 1.85. See `docs/decisions.md`.
- `rustfmt.toml` trimmed to stable-only options (no `group_imports`, no `imports_granularity`).
- `release.yml` hand-written per cargo-dist 0.22.1 conventions instead of `cargo dist init`.
- `compile::mask::GeqOval` carries `plane_w/h` + `oval_w/h` so alphamerge sizes match the canvas.
- `exec::runner::map_label` distinguishes raw stream refs (`0:a`) from filter labels (`[foo]`).

### Known limitations
- Subtitles burn-in requires FFmpeg built with libass; Homebrew's default formula is not. Test 2 (LFC MVP) is feature-gated on `visual`.
- Feathered oval masks render with hard edges; boxblur pass pending.
- PNG masks accepted in the schema but not yet compiled.
- Font resolution is a placeholder — fontconfig wiring lands in a follow-up.
