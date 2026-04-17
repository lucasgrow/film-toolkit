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
- `release.yml` — runs on version tag push; builds release artifacts via `cargo-dist` (added in task 03).

Local: `cargo fmt && cargo clippy && cargo test` before pushing. Pre-commit hook (added in later task) enforces this.

## Dependencies

See `Cargo.toml` workspace section for pinned versions. Add new dependencies at workspace level, not per-crate, unless isolated to one crate.

## Release

TBD (task 03 wires it up).
