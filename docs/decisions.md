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

## Task 28 — PT-BR aggressive fillers exclude `tá`/`né`/`tipo` from defaults (2026-04-28)

**PRD said:** Filler list conservative by default; aggressive opt-in via `--aggressive`.

**Actually did:** Same, plus a comment in `presets/fillers-pt.txt` calling out that `tá`/`né`/`tipo` carry voice DNA for many native speakers and must never default-cut. Added a regression test (`conservative_pt_keeps_lucas_voice`) that asserts `tá` survives the default PT pass.

**Reason:** Lucas's voice signature uses these words intentionally. A silent default that cut them would be a footgun for any creator with informal BR-PT delivery.

**Impact:** Aggressive PT cuts must be opt-in. Future presets per dialect (e.g., PT-PT) can override the list.

---

## Task 28 — `cut_ranges` allowed to overlap (2026-04-28)

**PRD said:** `cut_ranges` cover every gap between `keep_ranges` plus leading/trailing silence; informative.

**Actually did:** A `Filler` cut and a `Silence` cut can overlap in regions where a filler word landed inside a silence gap (when the silence detector ran on the kept-words list, it saw the filler word's range as part of the gap).

**Reason:** Both pieces of information are useful for human auditing. Subtracting filler ranges from silence ranges to enforce disjoint cuts adds complexity without changing the load-bearing `keep_ranges`.

**Impact:** Consumers of `cut_ranges` must not assume disjointness. Documented in [Editing](src/editing.md). `keep_ranges` remains the source of truth.

---

## Task 29 — `--report` plain-text only, no NDJSON yet (2026-04-28)

**PRD said:** Print a summary; mention NDJSON event for `--json` mode.

**Actually did:** Plain-text only via `println!`. NDJSON event for `edit_report` is deferred.

**Reason:** Keep v1 minimal. The summary is informational; agents calling `filmkit edit` can parse `edl.json` directly for structured data.

**Impact:** When `filmkit` adds a global `--json` mode for `edit`, an `EditReportEvent` should be added to Contract 5 in a separate task.

---
