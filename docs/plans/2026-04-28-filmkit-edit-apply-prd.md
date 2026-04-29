# filmkit edit-apply — Phase 8 PRD

> **Status:** APROVADO. 1 task (31) em phase 8.
> **Executor:** Blind Claude Code agent, sequential via Ralph Loop.
> **Base PRDs:** `docs/plans/PRD.md` (v0.1.0), `docs/plans/2026-04-28-filmkit-edit-prd.md` (phase 7).

---

## Meta

Materializa um `edl.json` sobre um `project.json` existente: substitui um único `ClipLayer` por N `ClipLayer`s, um por `KeepRange`, com `src_in`/`src_out` apropriados e `in_time`/`out` packeados num timeline contínuo do canvas.

## Motivação

Phase 7 fechou a metade textual do trim (`words.json` → `edl.json`). Sem `edit-apply`, o EDL fica inerte — quem quer renderizar precisa traduzir manualmente N `KeepRange`s pra N `ClipLayer`s. Esse comando fecha o pipeline.

```text
raw.mp4
  → filmkit transcribe → words.json
  → filmkit edit       → edl.json
  → filmkit edit-apply → project.json (mutado)
  → filmkit render     → final.mp4
```

## Decisões

| Tópico | Decisão | Razão |
|---|---|---|
| Identificação do clip | `--clip-id ID` obrigatório se houver mais de um clip; opcional se for único | Evita ambiguidade silenciosa em projetos complexos |
| Transitions | `in_transition` só no primeiro novo clip; `out_transition` só no último; demais sem | Transições só fazem sentido nas bordas externas do trim |
| Transform/mask/motion | Copiados intactos em cada novo clip | Não há como interpolar; usuário ajusta manualmente se quiser variar |
| Outros layers (text/audio/captions) | Não tocados | Resincronização manual é responsabilidade do usuário; documentado |
| Canvas duration | Atualiza pra `max(canvas.duration, last_clip.out)` automaticamente | Caso contrário o último clip excede o canvas e o render falha |
| ID dos novos clips | `<original-id>__keep-N` (N começando em 0) | Determinístico, fácil de inspecionar; preserva original como prefixo |
| Ordering das tracks/layers | Preserva — só substitui o clip alvo na mesma posição | Não toca composição em volta |
| Edge case: EDL com 1 keep range | Vira 1 clip novo (não no-op) | Mesmo flow pra simplicidade; `src_in`/`src_out` aplicados |
| Edge case: clip ainda tem `src_in` original | Erro: `clip_already_trimmed` | EDL é em coordenadas do source; misturar trims é ambíguo |
| Source path mismatch | Warn-only se EDL `source_path` != clip `src` | Permite paths relativos diferentes; nome do arquivo costuma bater |

## Contracts

### Contract 6 additions: error codes

| Code | Meaning | Exit |
|---|---|---|
| `edit_apply_clip_not_found` | `--clip-id` não bate com nenhum `ClipLayer` no projeto | 2 |
| `edit_apply_ambiguous_clip` | Mais de um clip e `--clip-id` não fornecido | 2 |
| `edit_apply_already_trimmed` | Clip alvo já tem `src_in`/`src_out` setado | 2 |
| `edit_apply_source_mismatch` | EDL `source_path` não bate com clip `src` (warn-only por default; erro com `--strict-source`) | 2 |

### Contract 8 additions: CLI

```
filmkit edit-apply <project.json> <edl.json>
                  [--clip-id ID]      # required if >1 ClipLayer
                  [--track ID]        # optional hint to narrow search
                  [--strict-source]   # promote source_path warning to error
                  [--dry-run]         # print resulting JSON to stdout, don't write
```

## Tasks

### Task 31 — `filmkit edit-apply` end-to-end

**Phase:** 8
**Depends on:** task-30
**Inputs:**
- `crates/filmkit-core/src/schema/edl.rs`
- `crates/filmkit-core/src/schema/project.rs`
- `crates/filmkit-core/src/edit/mod.rs`

**Outputs:**
- `crates/filmkit-core/src/edit/apply.rs` (NEW: pure `apply_edl(&Project, &EdlFile, ApplyOptions) -> Result<Project>`)
- `crates/filmkit-core/src/edit/mod.rs` (UPDATE: `pub mod apply` + re-export)
- `crates/filmkit/src/cli.rs` (UPDATE: `Command::EditApply` + `EditApplyArgs`)
- `crates/filmkit/src/commands/edit_apply.rs` (NEW)
- `crates/filmkit/src/commands/mod.rs` (UPDATE)
- `crates/filmkit/src/main.rs` (UPDATE: dispatch sync)
- `crates/filmkit/tests/edit_apply_integration.rs` (NEW)
- `docs/src/cli-reference.md` (UPDATE: edit-apply entry)
- `docs/src/editing.md` (UPDATE: workflow now ends in edit-apply, not future-tense)
- `CHANGELOG.md` (UPDATE: `[Unreleased]`)

**Steps:**
1. `apply_edl` impl: validate clip-not-found / ambiguous / already-trimmed / source mismatch; build N new ClipLayers; preserve transform/mask/motion; transitions only on edges; pack `in_time` cumulatively from original `clip.in_time`; update `canvas.duration` if needed.
2. L1 + L2 tests: 1 keep range, 3 keep ranges (canonical EDL), preserve_transform, transition_edges, ambiguous_clip_error, already_trimmed_error, source_mismatch_warn_vs_strict, canvas_duration_update.
3. Insta snapshot of mutated project for canonical EDL fixture.
4. CLI wiring + integration test (synthetic project + EDL → assert N clips with right `src_in`/`src_out`).
5. Docs.
6. `cargo fmt && cargo clippy && cargo test && python3 scripts/verify-docs.py`.

## Out of scope

- Self-eval visual loop (still future).
- Auto-resync of audio/text layers — user adjusts manually.
- Multi-clip EDL apply (one EDL across multiple clips) — requires clip-range mapping; future task.
- Reverting an `edit-apply` (no `--unapply`).
