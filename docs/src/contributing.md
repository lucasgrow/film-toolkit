# Contributing

## Dev setup

```bash
git clone https://github.com/lucasgrow/film-toolkit
cd film-toolkit
cargo build
```

Requires FFmpeg ≥ 6.0 on PATH (`brew install ffmpeg` / `apt install ffmpeg`).

## CI

Three workflows:

- `ci.yml` — runs on every PR and push to `main`. Jobs: `fmt`, `clippy`, `test` (Ubuntu + macOS), `build`.
- `audit.yml` — `cargo audit` weekly and on PRs touching `Cargo.toml`/`Cargo.lock`.
- `release.yml` — runs on version tag push; builds release artifacts via `cargo-dist`.

Local: `cargo fmt && cargo clippy && cargo test` before pushing. Pre-commit hook (added in later task) enforces this.

## Testing

Four layers, each adding one guarantee on top of the previous:

| Layer | Scope | Tool | Runtime |
|-------|-------|------|---------|
| L1 — unit | Schema round-trip, IR logic, validation rules | `cargo test` | <100 ms |
| L2 — snapshot | Compiler output strings (filter_complex) | `insta` (review with `cargo insta review`) | <500 ms |
| L3 — integration | Real FFmpeg subprocess against small fixtures | `cargo test --test integration` | <10 s |
| L4 — visual regression | SSIM against golden MP4 (feature-gated, task-25) | `cargo test --features visual` | <30 s |

L1/L2/L3 run in CI on every PR. L4 runs on nightly + release.

### Generating fixtures

Tiny MP4/WAV fixtures for L3 tests live at `tests/fixtures/`. Regenerate them when FFmpeg defaults change:

```bash
bash scripts/gen-fixtures.sh
```

This produces:

- `clip-1s.mp4` — 1 s black 1080×1920 @ 30 fps H.264 clip.
- `audio-1s.wav` — 1 s silent mono 16 kHz PCM audio.
- `audio-1s-music.wav` — 1 s 440 Hz sine wave (mono, 16 kHz).

Fixtures are committed to the repo (they are small, ~40 KB each) so tests run offline without regenerating them.

### L4 visual regression

The `mvp_lfc` test exercises the full Learn From Christ structure (oval mask + subtitles + audio duck) end-to-end. It is feature-gated on `visual` because the host FFmpeg must be built with libass to burn ASS subtitles. Homebrew's default formula is not; Linux packages typically are.

```bash
cargo test --features visual --test mvp_lfc
```

`.github/workflows/visual.yml` runs the suite nightly on Ubuntu (which ships ffmpeg+libass by default) plus on demand via `workflow_dispatch`.


## Dependencies

See `Cargo.toml` workspace section for pinned versions. Add new dependencies at workspace level, not per-crate, unless isolated to one crate.

## Release

Releases are produced by `cargo-dist` on tag push.

### Process

1. Update `CHANGELOG.md` — move items from `## [Unreleased]` to `## [X.Y.Z] — YYYY-MM-DD`.
2. Bump version in workspace `Cargo.toml` `[workspace.package] version`.
3. Commit: `git commit -m "chore: release vX.Y.Z"`
4. Tag: `git tag vX.Y.Z`
5. Push: `git push origin main --tags`

`release.yml` builds for 4 targets, creates GitHub Release with:
- `.tar.xz` per target
- Shell installer (`curl -LsSf .../install.sh | sh`)
- Homebrew formula update (in `lucasgrow/homebrew-filmkit` repo)
- Checksums

### Schema versioning

`project.json` `schema_version` is decoupled from crate version. Breaking schema changes require both bumps. See `docs/src/schema.md` for rules.

### cargo-dist

The `.github/workflows/release.yml` was initially hand-written following cargo-dist 0.22.1 conventions. To regenerate from canonical sources, install `cargo-dist` locally and run `cargo dist init`.
