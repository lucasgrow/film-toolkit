# CLI Reference

`filmkit` surfaces every primitive needed to assemble a `project.json` and render it.

## Global flags

| Flag        | Purpose                                                                                 |
|-------------|-----------------------------------------------------------------------------------------|
| `--json`    | Emit NDJSON events to stdout (auto-enabled when stdout is not a TTY).                   |
| `--quiet`   | Suppress progress output.                                                               |
| `--verbose` | Increase log verbosity (`-v`, `-vv`, `-vvv`).                                           |
| `--help`    | Print usage for the current command.                                                    |
| `--version` | Print the `filmkit` version.                                                            |

## Subcommands

### `filmkit new <project.json>`

Create a new `project.json` with the given canvas parameters.

```bash
filmkit new francisco-sultan.json --size 1080x1920 --fps 30 --duration 37 --bg '#000000'
```

Flags: `--size WxH`, `--fps N`, `--duration SECS`, `--bg COLOR`, `--name STR`.

### `filmkit render <project.json>`

Render a project to MP4. A template + slots pair may be used instead of a direct project path.

```bash
filmkit render project.json --out final.mp4
filmkit render --template lfc-short --slots slots.json --out final.mp4
```

Flags: `--out PATH` (required), `--template NAME`, `--slots PATH`, `--dry-run`, `--force`.

### `filmkit compile <project.json>`

Print the FFmpeg `filter_complex` without running ffmpeg. Useful for debugging.

```bash
filmkit compile project.json
```

Flags: `--dry-run` (validate only; do not print the filter graph).

### `filmkit add-clip <project.json> <src>`

Append a clip layer. Times, mask, Ken Burns motion, and placement are configurable.

```bash
filmkit add-clip francisco-sultan.json clips/shot-01.mp4 --in 0 --out 4 --mask oval:900x1100 --ken-burns --y 600
```

Flags: `--id`, `--track` (default `main`), `--in`, `--out`, `--src-in`, `--src-out`, `--mask`, `--ken-burns`, `--x`, `--y`.

### `filmkit add-text <project.json>`

Append a drawtext overlay layer.

```bash
filmkit add-text francisco-sultan.json --value "UM FRADE" --persistent --position top --size 52
```

Flags: `--value`, `--id`, `--track` (default `overlay`), `--persistent`, `--in`, `--out`, `--font`, `--size`, `--color`, `--position`.

### `filmkit add-audio <project.json> <src>`

Append an audio track, optionally with sidechain ducking.

```bash
filmkit add-audio francisco-sultan.json audio/trilha.mp3 --track music --volume-db -18 --duck --duck-sidechain voice
```

Flags: `--id`, `--track` (default `voice`), `--in`, `--out`, `--volume-db`, `--duck`, `--duck-sidechain`.

### `filmkit add-subtitles <project.json> <src.ass>`

Append a burned-in subtitles layer from an ASS or SRT file.

```bash
filmkit add-subtitles francisco-sultan.json captions.ass
```

Flags: `--id`, `--track` (default `captions`).

### `filmkit transcribe <audio> --out words.json`

Transcribe an audio file into a word-level JSON document (consumed by `filmkit kinetic`).

```bash
filmkit transcribe audio/narr.mp3 --out words.json --language pt
```

Flags: `--language`, `--model` (default `whisper-large-v3-turbo`).

Requires `GROQ_API_KEY` in the environment or via `filmkit config set groq.api_key`.

### `filmkit kinetic <words.json> <highlights.json> --out captions.ass`

Build an ASS kinetic captions file. `--from-markdown SCRIPT.md` substitutes for `highlights.json` by extracting `**bolded**` tokens from a script.

```bash
filmkit kinetic words.json highlights.json --style lfc --out captions.ass
filmkit kinetic --from-markdown script.md --audio narr.mp3 --style lfc --out captions.ass
```

Flags: `--style` (default `lfc`), `--style-file`, `--from-markdown`, `--audio`.

### `filmkit edit-apply <project.json> <edl.json>`

Splice an EDL onto a project: replace one `ClipLayer` with N clips (one per `KeepRange`), each carrying `src_in`/`src_out` from the EDL. Other layers are untouched.

```bash
filmkit edit-apply project.json edl.json --clip-id intro
filmkit edit-apply project.json edl.json --clip-id intro --dry-run
```

Flags:

| Flag | Default | Purpose |
|------|---------|---------|
| `--clip-id ID` | — | Required when more than one `ClipLayer` exists in the search scope. |
| `--track ID` | — | Restrict the search to a specific track. |
| `--strict-source` | off | Treat an EDL `source_path` ≠ clip `src` mismatch as a hard error instead of a warning. |
| `--dry-run` | off | Print the resulting JSON to stdout instead of overwriting `<project.json>`. |

**Side effects:**

- `canvas.duration` bumps automatically to fit the trimmed material if it would otherwise overflow.
- New clip ids: `<original-id>__keep-{N}` (or `clip-{idx}__keep-{N}` if the original had no id).
- `in_transition` survives only on the first new clip; `out_transition` only on the last.
- Other layers (text, audio, captions) are NOT resynced — they keep their original timestamps and may need manual adjustment.

Errors: `clip_not_found`, `ambiguous_clip` (no `--clip-id` with multiple matches), `already_trimmed` (target clip already has `src_in`/`src_out`), `source_mismatch` (with `--strict-source`), or `empty_edl`.

See [Editing](editing.md) for the full pipeline.

### `filmkit edit <words.json> --out edl.json`

Compute an [Edit Decision List](schema.md#edljson-contract-9) by detecting filler words and silence gaps in a `words.json`. Pure CPU-bound, no FFmpeg, no network.

```bash
filmkit transcribe raw.mp4 --out words.json
filmkit edit words.json --out edl.json --report
filmkit edit words.json --out edl.json --language pt --aggressive
```

Flags:

| Flag | Default | Purpose |
|------|---------|---------|
| `--out PATH` | required | Output `edl.json`. |
| `--silence-threshold SECS` | `0.4` | Inter-word gap above this is cut as silence. |
| `--min-keep SECS` | `0.3` | Keep ranges shorter than this are dropped. |
| `--min-gap SECS` | `0.05` | Padding shrunk off each side of every keep range. |
| `--fillers-file PATH` | — | Override the built-in filler list. One word per line; `[aggressive]` separates tiers. |
| `--aggressive` | off | Include speech crutches (`like`, `tipo`, `né`). Off by default to preserve voice DNA. |
| `--language CODE` | from `words.json` | Override the language detected by `filmkit transcribe`. |
| `--report` | off | Print one-line summary `edl: 32.0s kept · 18.0s removed (36%) · …` after writing. |

Errors: rejects `words.json` with unsupported `schema_version`, zero words, or an algorithm result with no `keep_ranges` (every word matched a filler).

See [Editing](editing.md) for the full workflow.

### `filmkit config { get | set | list }`

Read or persist configuration values (stored in `~/.config/filmkit/config.toml`).

```bash
filmkit config set groq.api_key gsk_...
filmkit config get groq.api_key
filmkit config list
```

### `filmkit cache { list | clean | path }`

Inspect or clean the render cache (`~/.cache/filmkit/`).

```bash
filmkit cache list
filmkit cache clean --older-than 30
filmkit cache path
```

## Exit codes

See [Errors](errors.md) for the stable exit code table used by scripts and agents to decide retry/abort.

## Output modes

`filmkit` picks an output backend automatically:

- **TTY** — stdout is a terminal, `--json` is off: `indicatif` progress bar with live fps / percent.
- **JSON (NDJSON)** — `--json` forced OR stdout is piped/redirected: one JSON event per line on stdout (schema Contract 5).
- **Quiet** — `--quiet` suppresses all progress.

Event fields mirror Contract 5 of the PRD:

```text
{"event":"start","v":1,"op":"render"}
{"event":"ffmpeg","v":1,"stage":"encode","pct":42,"fps":120}
{"event":"done","v":1,"output":"final.mp4","duration_s":14.3,"size_bytes":12345678}
```

Agents should pipe stdout and parse line-by-line.
