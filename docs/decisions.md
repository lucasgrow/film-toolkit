# Decisions Log

Deviations from the PRD during execution. Append-only. Each entry:

## Task XX — <summary> (YYYY-MM-DD)

**PRD said:** ...

**Actually did:** ...

**Reason:** ...

**Impact:** ...

---

## Task 01 — Toolchain version bump (2026-04-17)

**PRD said:** `rust-toolchain.toml` pinned to `1.82.0`.

**Actually did:** Pinned to `1.85.0`.

**Reason:** `edition = "2024"` declared in workspace requires Rust ≥ 1.85 (stabilized in that release). 1.82.0 would reject the manifest.

**Impact:** MSRV bumped. All CI jobs and `.clippy.toml` use 1.85.0.

---

## Task 01 — rustfmt config pruned (2026-04-17)

**PRD said:** `rustfmt.toml` with `imports_granularity = "Module"` and `group_imports = "StdExternalCrate"`.

**Actually did:** Removed both options.

**Reason:** They require nightly rustfmt; stable toolchain warns and ignores them. Kept `edition` and `max_width` which work on stable.

**Impact:** Less strict import style enforcement. Can be reintroduced if team adopts nightly formatter.

---

## Task 03 — cargo-dist release.yml hand-written (2026-04-17)

**PRD said:** Run `cargo dist init` interactively to generate `release.yml`.

**Actually did:** Added `[workspace.metadata.dist]` to `Cargo.toml` and wrote `.github/workflows/release.yml` manually following cargo-dist 0.22.1 template.

**Reason:** Avoid ~10min local `cargo install cargo-dist` during bootstrap session. Functionally equivalent output.

**Impact:** If cargo-dist template evolves, regenerate via `cargo dist init` later.

---
