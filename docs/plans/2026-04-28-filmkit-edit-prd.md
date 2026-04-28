# filmkit edit — Phase 7 PRD

> **Status:** APROVADO. 4 tasks (27–30) em phase 7.
> **Executor:** Blind Claude Code agent, sequential via Ralph Loop.
> **Base PRD:** `docs/plans/PRD.md` (v0.1.0 — phases 1–6, tasks 1–26).

---

## Meta

- Adiciona `filmkit edit` ao CLI: gera EDL (Edit Decision List) a partir de `words.json` detectando silêncio + filler words.
- 4 tasks atomic, 1 commit por task, crash-safe via `progress.json`.
- Reuso máximo do que já existe: `WordsFile` schema, `ClipLayer.src_in`/`src_out`, padrão de subcommand sync (sem tokio).
- Nenhuma alteração em `compile/`, `exec/`, render path. `edit` só produz EDL.

## Motivação

Vídeo Nate Herk (`Aw3BkmhYu4I`) + comparação `Hyperframes` (HeyGen) e `video-use` (Browser-use) tornaram clara a peça que falta no pipeline: **trim automatizado de fillers/silêncios**. video-use cobre isso em Python+Chrome+ElevenLabs. film-toolkit já tem o input (`filmkit transcribe` produz `words.json` word-level) e a saída (`ClipLayer.src_in`/`src_out`). Falta só o algoritmo + um EDL contract + um subcommand.

A aplicação do EDL ao `project.json` (gerar N ClipLayers a partir de N keep_ranges) fica em fase futura — escopo aqui é só **produzir** o EDL.

## Decisões

| Tópico | Decisão | Razão |
|---|---|---|
| Aplicação ao project.json | Task separada futura | Isola lógica e permite testar EDL puro primeiro |
| Filler default | Conservador (interjeições puras: uh, um, eh, hmm, ah) | Voz do Lucas usa "tá/pra/né" como assinatura — opt-in via `--aggressive` |
| Confidence threshold | Só warn, não corta | Whisper dá baixa confidence em pontos válidos |
| EDL schema | Guarda `keep_ranges` (load-bearing) + `cut_ranges` (info-only) | Cuts informativos pro humano debugar |
| Audio fades | Render aplica via `AudioLayer.fade_in/fade_out` (já existe) | EDL fica geometria pura, sem audio processing |
| min_keep_s | Default 0.3s | Anti-clique, drop ranges minúsculos |
| min_gap_s | Default 0.05s | Pad em cada cut, head-room contra pops |
| silence_threshold_s | Default 0.4s | Empírico — gaps menores que isso são respiração natural |

## Stack additions

Nenhuma. Tudo cabe em deps já presentes (`serde`, `schemars`, `thiserror`, `clap`, `insta`).

## Conventions

Mesmas do PRD original. Commit format: `task-NN: <title>` via `complete-task.py`.

## Security Baseline

Nada novo. Filler list embed via `include_str!` (não é asset externo, sem path traversal). `--fillers-file path` resolve igual aos outros paths (canonicalize + check dentro do project root).

## Contracts

### Contract 9: `edl.json` — Edit Decision List

```rust
// filmkit-core/src/schema/edl.rs

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct EdlFile {
    pub schema_version: String,        // "1.0"
    pub source_path: PathBuf,
    pub source_duration_s: f64,
    pub keep_ranges: Vec<KeepRange>,   // load-bearing
    #[serde(default)]
    pub cut_ranges: Vec<CutRange>,     // info-only
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct KeepRange {
    pub start_s: f64,
    pub end_s: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct CutRange {
    pub start_s: f64,
    pub end_s: f64,
    pub reason: CutReason,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CutReason {
    Silence,
    Filler { word: String },
    LeadingSilence,
    TrailingSilence,
    BelowMinKeep,
}
```

**Invariants:**
- `keep_ranges` ordenado por `start_s`, sem overlap.
- Para todo `KeepRange`: `end_s > start_s` e `end_s - start_s >= min_keep_s` (exceto edge cases documentados).
- `0.0 <= start_s, end_s <= source_duration_s`.
- `cut_ranges` cobrem todo gap entre keep_ranges + leading/trailing.

### Contract 6 additions: error codes

| Code | Meaning | Exit |
|---|---|---|
| `words_invalid` | `words.json` falhou validation (schema_version unsupported, words vazias, end<start) | 2 |
| `edit_no_keep_ranges` | Algoritmo produziu 0 keep_ranges (tudo filler/silêncio) | 2 |
| `fillers_file_invalid` | `--fillers-file` não pôde ser parseado (UTF-8, paths) | 3 |

### Contract 8 additions: CLI

```
filmkit edit <words.json> --out <edl.json>
            [--silence-threshold S]   # default 0.4
            [--min-keep S]            # default 0.3
            [--min-gap S]             # default 0.05
            [--fillers-file PATH]     # override built-in
            [--aggressive]            # include "tipo/né/tá" (PT) + "like/basically" (EN)
            [--language CODE]         # override words.language
            [--report]                # imprime resumo após gravar EDL
```

## Tasks

### Task 27 — Contract 9 EDL schema types

**Phase:** 7
**Depends on:** task-26
**Inputs:** `crates/filmkit-core/src/schema/mod.rs`
**Outputs:**
- `crates/filmkit-core/src/schema/edl.rs`
- `crates/filmkit-core/src/schema/mod.rs` (re-export)
- `crates/filmkit-core/src/schema/tests.rs` (round-trip test for EDL)
- `docs/src/schema.md` (Contract 9 section)
- `crates/filmkit-core/src/schema/snapshots/` (insta snapshot if applicable)

**Steps:**
1. Implement `EdlFile`, `KeepRange`, `CutRange`, `CutReason` per Contract 9
2. Add `pub mod edl` to `schema/mod.rs`, re-export types
3. Round-trip test: serialize → deserialize → assert PartialEq (insta snapshot of canonical EDL)
4. Update `docs/src/schema.md` with Contract 9 section
5. `cargo fmt && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`

### Task 28 — `edit` module: compute_edl + silence + fillers

**Phase:** 7
**Depends on:** task-27
**Inputs:** `crates/filmkit-core/src/schema/edl.rs`, `crates/filmkit-core/src/schema/words.rs`
**Outputs:**
- `crates/filmkit-core/src/edit/mod.rs` (compute_edl + EditOptions)
- `crates/filmkit-core/src/edit/silence.rs`
- `crates/filmkit-core/src/edit/fillers.rs`
- `crates/filmkit-core/src/edit/presets/fillers-en.txt`
- `crates/filmkit-core/src/edit/presets/fillers-pt.txt`
- `crates/filmkit-core/src/edit/tests.rs`
- `crates/filmkit-core/src/edit/snapshots/` (insta L2)
- `crates/filmkit-core/src/lib.rs` (pub mod edit)

**Steps:**
1. Define `EditOptions` struct with all knobs (defaults explicit)
2. Implement `fillers::FillerSet::for_language(code, aggressive) -> HashSet<String>` with `include_str!` of presets
3. Implement `silence::detect_gaps(words, audio_duration_s, threshold_s) -> Vec<CutRange>` (handles leading/trailing)
4. Implement `compute_edl(words, opts) -> EdlFile`:
   a. Per word: kept or filler-cut
   b. Merge consecutive keep words into ranges
   c. Insert silence cuts (gaps + leading/trailing)
   d. Drop keep_ranges < min_keep_s (with `BelowMinKeep` cut)
   e. Shrink each keep_range by `min_gap_s/2` on each side
5. L1 tests: each branch (filler isolated, silence gap, leading, trailing, all-filler, single-word, end<=start skip+warn, 0 words → empty)
6. L2 insta snapshot of EDL for canonical 20-word fixture
7. `cargo fmt && cargo clippy && cargo test`

### Task 29 — `filmkit edit` CLI subcommand

**Phase:** 7
**Depends on:** task-28
**Inputs:** `crates/filmkit-core/src/edit/mod.rs`
**Outputs:**
- `crates/filmkit/src/cli.rs` (UPDATE: `Command::Edit(EditArgs)` + struct)
- `crates/filmkit/src/commands/edit.rs` (NEW)
- `crates/filmkit/src/commands/mod.rs` (UPDATE)
- `crates/filmkit/src/main.rs` (UPDATE: dispatch sync)
- `crates/filmkit/tests/edit_integration.rs` (NEW: end-to-end fixture → EDL)
- `docs/src/cli-reference.md` (UPDATE: edit entry per Contract 8)

**Steps:**
1. Add `EditArgs` to `cli.rs` with all flags from Contract 8
2. Add `Command::Edit(EditArgs)` variant
3. Implement `commands/edit.rs::run(args)` — sync, no tokio:
   - Load `words.json` → validate (schema_version, non-empty, end>=start per word)
   - Load fillers (built-in or `--fillers-file`)
   - Build `EditOptions`, call `compute_edl`
   - Error if `keep_ranges.is_empty()` → `edit_no_keep_ranges` exit 2
   - Write `edl.json` (pretty)
   - If `--report`: print to stdout `cuts: N | removed: X.Xs (Y.Y%)` (or NDJSON event in `--json` mode — keep simple for v1, plain text)
4. Wire into `main.rs` `Command::Edit(a) => commands::run_edit(a)`
5. Integration test: fixture `words.json` → run command → assert `edl.json` matches expected (read JSON, structural compare)
6. Update `docs/src/cli-reference.md` with full Contract 8 entry
7. `cargo fmt && cargo clippy && cargo test`

### Task 30 — docs + CHANGELOG + verify-docs rule

**Phase:** 7
**Depends on:** task-29
**Inputs:** `crates/filmkit/src/commands/edit.rs`
**Outputs:**
- `docs/src/editing.md` (NEW: end-to-end workflow chapter)
- `docs/src/SUMMARY.md` (UPDATE: link to editing.md)
- `scripts/verify-docs.py` (UPDATE: add rule `edit/` → `editing.md`)
- `CHANGELOG.md` (UPDATE: `[Unreleased] ### Added`)
- `docs/decisions.md` (UPDATE: log decisions tomadas em tasks 27–29)

**Steps:**
1. Write `docs/src/editing.md`: workflow `transcribe → edit → render`, defaults, exemplo Lucas, link futuro pra `edit-apply`
2. Add entry to `docs/src/SUMMARY.md` (sob "Workflows" ou após `kinetic-captions.md`)
3. Add rule in `scripts/verify-docs.py` mapping `crates/filmkit-core/src/edit/` → `docs/src/editing.md`
4. Append to `CHANGELOG.md` `## [Unreleased]` → `### Added: filmkit edit — gera EDL detectando silêncio + filler words (Contract 9)`
5. Append decisions to `docs/decisions.md` (filler conservador, EDL split keep/cut, etc.)
6. `cargo fmt && cargo clippy && cargo test && python3 scripts/verify-docs.py`

## Living Documentation

`editing.md` é parte do contrato de tasks 28-30. verify-docs.py reforça via regra nova.

## Out of scope

- `filmkit edit-apply <project.json> <edl.json>` — task futura (phase 8)
- Self-eval visual loop (estilo video-use) — opção futura
- Filler list TOML preset por idioma — só quando 3+ idiomas pedirem
- Confidence-based cuts — fica permanente no warn-only
- Multi-source EDL (combinar 2 raw files) — fora de v0.2
