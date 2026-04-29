# Editing

`filmkit edit` reads a `words.json` and writes an [Edit Decision List](schema.md#edljson-contract-9) (`edl.json`) describing which slices of the source to keep and which to drop, with reasons.

The algorithm is purely textual: it never opens the video, never invokes FFmpeg, never makes a network call. Cut decisions come from word-level timestamps + a configurable list of filler words + a silence-gap threshold. This is the same idea browser-use's `video-use` uses to keep the LLM out of the pixel buffer — film-toolkit just bakes it into a Rust function.

## Pipeline

```text
audio.mp3   ─┐
             ├─►  filmkit transcribe  ─►  words.json  ─┐
                                                       ├─►  filmkit edit  ─►  edl.json
                                       fillers preset ─┘
```

`filmkit edit-apply` materializes each `KeepRange` as a `ClipLayer` with `src_in`/`src_out` on a `project.json`, packing them onto a continuous canvas timeline.

## Quick start

```bash
filmkit new project.json --duration 50
filmkit add-clip project.json raw.mp4 --id intro --in 0 --out 50
filmkit transcribe raw.mp4 --out words.json --language pt
filmkit edit words.json --out edl.json --language pt --report
filmkit edit-apply project.json edl.json --clip-id intro
filmkit render project.json --out final.mp4
```

The `--report` flag prints a one-line summary after writing:

```text
edl: 32.0s kept · 18.0s removed (36.0%) · 7 cuts (1 filler / 6 silence)
```

## What gets cut

| Reason | What it means |
|---|---|
| `silence` | Inter-word gap longer than `--silence-threshold` (default `0.4` s). |
| `leading_silence` | Silence at the head of the source before the first kept word. |
| `trailing_silence` | Silence at the tail of the source after the last kept word. |
| `filler` | A word matched the active filler set (interjection by default; speech crutches with `--aggressive`). |
| `below_min_keep` | A keep range was shorter than `--min-keep` (default `0.3` s) after the silence/filler pass. |

`keep_ranges` is the load-bearing output. `cut_ranges` is informative — it explains every dropped slice with its reason so you can audit the edit without rerunning the algorithm.

## Filler tiers

Two tiers per language, controlled by `--aggressive`:

| Tier | Default? | Examples (EN) | Examples (PT) |
|---|---|---|---|
| Conservative | always on | `uh`, `um`, `eh`, `hmm`, `ah`, `mm` | `uh`, `um`, `eh`, `hmm`, `ah`, `ahn` |
| Aggressive | opt-in (`--aggressive`) | `like`, `basically`, `literally`, `actually` | `tipo`, `né`, `tá`, `sabe`, `viu` |

The PT-BR aggressive tier is **off by default on purpose** — words like `tá`, `né`, and `tipo` carry voice DNA for many native speakers. Turn `--aggressive` on only when you know your style tolerates it.

To bring your own list:

```bash
filmkit edit words.json --out edl.json --fillers-file my-fillers.txt
```

The file format is one word per line; blank lines and `#` comments are ignored; a literal `[aggressive]` line marks the second tier.

## Tuning

| Flag | Default | When to change |
|---|---|---|
| `--silence-threshold` | `0.4` | Lower for snappier delivery (`0.25`); higher to keep natural breaths (`0.6`+). |
| `--min-keep` | `0.3` | Lower if you have legitimate one-word phrases shorter than 300 ms; raise to drop micro-fragments. |
| `--min-gap` | `0.05` | Padding shrunk off each kept range to avoid clicks. Increase if you hear pops at cut boundaries; decrease for tight word-boundary cuts. |

## Edge cases

- **Zero kept words.** If every word is a filler, `filmkit edit` exits with `edit_no_keep_ranges` (exit 2). Lower `--aggressive`, fix the source, or supply a different `--fillers-file`.
- **Transcript bug words** (`end <= start`) are silently dropped. The CLI does not abort.
- **Low-confidence words** are kept. Whisper's confidence is too noisy to drive cuts; use it as a hint when reviewing the output.
- **Schema drift.** A `words.json` whose `schema_version` is not `"1.0"` is rejected; bump the runtime first.

## Worked example

Lucas's 50-second raw take, used in the PRD addendum:

```bash
filmkit transcribe raw/intro.mp4 --out raw/intro.words.json --language pt
filmkit edit raw/intro.words.json --out raw/intro.edl.json --report
# edl: 32.5s kept · 17.8s removed (35.4%) · 5 cuts (1 filler / 4 silence)
```

The resulting EDL keeps three clean ranges, drops the leading silence, one `uh` retake, and the trailing tail. See [`edl-canonical.json`](https://github.com/lucasgrow/film-toolkit/blob/main/crates/filmkit-core/tests/fixtures/schema/edl-canonical.json) for the canonical shape.

## Applying the EDL: `filmkit edit-apply`

`filmkit edit-apply <project.json> <edl.json>` splices the EDL onto a project. It replaces a single `ClipLayer` with N new clips, one per `KeepRange`, each carrying `src_in`/`src_out` so FFmpeg trims the source at render time.

```bash
filmkit edit-apply project.json edl.json --clip-id intro
filmkit edit-apply project.json edl.json --clip-id intro --dry-run
```

What changes:

- The target `ClipLayer` is replaced **in place** by N clips (`<id>__keep-0`, `<id>__keep-1`, …).
- Each new clip's `in_time` is packed sequentially from the original `in_time`, so the canvas timeline is continuous.
- `transform`, `mask`, `motion` are copied verbatim into every new clip.
- `in_transition` survives only on the first new clip; `out_transition` only on the last.
- `canvas.duration` is bumped to fit if the trimmed material would otherwise overflow.

What does **not** change:

- Other layers (text overlays, audio, captions) keep their original timestamps. If they were synced to the un-trimmed source, they need manual resync after `edit-apply`.
- Other clips, on the same track or others, are untouched.

### Disambiguation

If the project has more than one `ClipLayer`, you must narrow the search:

```bash
filmkit edit-apply project.json edl.json --clip-id intro
filmkit edit-apply project.json edl.json --track main --clip-id intro
```

Without a hint, `edit-apply` exits with `ambiguous_clip` (exit 2).

### Source path mismatch

By default, an EDL whose `source_path` differs from the target clip's `src` only warns:

```text
warn: EDL source_path ("raw.mp4") differs from clip src ("clips/raw.mp4"); applying anyway
```

Pass `--strict-source` to promote that to a hard error — useful in CI pipelines where the file-name match is part of the contract.

### Compounding trims is rejected

If the target clip already has `src_in` or `src_out`, `edit-apply` exits with `already_trimmed` rather than silently composing trims. Run `filmkit edit` against the already-trimmed source, or revert the clip to a clean state, then apply.

## Out of scope (today)

- **Self-eval visual loop** (re-render and screenshot at each cut boundary) — `min_gap` is the static guardrail until that arrives.
- **Confidence-based cuts** — kept off by design; warn-only.
- **Cross-source EDLs** (combine multiple raw takes) — out of v0.2 scope.
- **Auto-resync** of non-clip layers after `edit-apply` — manual for now.
- **Reverting** an `edit-apply` (`--unapply`) — keep a backup before applying.
