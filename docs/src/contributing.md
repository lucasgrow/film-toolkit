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
