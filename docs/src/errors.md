# Errors

Every error emitted by `filmkit` carries a stable `code` string that agents can match on for programmatic retry logic. Error messages may evolve across versions; **codes do not** unless the major version changes.

## Error codes

| Code                          | Meaning                                                                    | Exit |
|-------------------------------|----------------------------------------------------------------------------|------|
| `schema_invalid`              | `project.json` fails validation                                            | 2    |
| `schema_version_unsupported`  | `schema_version` higher than the runtime supports                          | 2    |
| `missing_asset`               | Clip / audio / font path does not exist                                    | 3    |
| `asset_outside_project`       | Path resolves outside the project root (after canonicalization)            | 3    |
| `duration_overflow`           | Layer `out` exceeds canvas duration                                        | 2    |
| `duration_invalid`            | Layer `out` ≤ `in`                                                         | 2    |
| `track_empty`                 | Track has no layers                                                        | 2    |
| `kinetic_preset_unknown`      | `--style <name>` not found in built-in presets                             | 2    |
| `template_slot_missing`       | Template references `$slot.X` but X is absent from `slots.json`            | 2    |
| `io_error`                    | Low-level filesystem error                                                 | 3    |

## Exit codes

| Code | Meaning                                  |
|------|------------------------------------------|
| 0    | Success                                  |
| 1    | Generic / internal error                 |
| 2    | Schema or validation error               |
| 3    | I/O error (missing file, permission, …)  |
| 4    | FFmpeg encode error                      |
| 5    | External API error (Groq, …)             |

Agents can match on both: retry on exit code `5` (transient external API), abort on `2` (user input bug).

## JSON error events

When invoked with `--json` or writing to a non-TTY stream, `filmkit` emits NDJSON error events:

```json
{"v":1,"event":"error","code":"missing_asset","message":"missing asset: clips/shot-01.mp4","context":{"layer_id":"shot-01","path":"clips/shot-01.mp4"}}
```

Fields:

- `v` — schema version (currently `1`).
- `event` — always `"error"` for error events.
- `code` — stable code from the table above.
- `message` — human-readable message (may change across versions).
- `context` — optional map with extra structured info (layer id, path, etc.).
- `hint` — optional actionable tip.

## Common issues

### `missing_asset`

A clip, audio track, subtitle file, or mask PNG referenced in `project.json` does not exist on disk. Check the `path` field in the error event.

### `asset_outside_project`

Paths referenced by a project must resolve inside the project root (directory containing `project.json`) or the user's home directory. Symlinks are canonicalized before checking. If you legitimately need assets from elsewhere, move them into the project tree.

### `schema_version_unsupported`

You are running an older `filmkit` against a newer `project.json`. Upgrade `filmkit` or downgrade the schema.

### `ffmpeg_not_found` / `ffmpeg_version_too_old`

Install FFmpeg ≥ 6.0 (`brew install ffmpeg` / `apt install ffmpeg`), or set `FILMKIT_FFMPEG` to the binary path.

## Exit code mapping (task-18)

`filmkit` classifies every failure by walking the error chain and matching on the underlying `filmkit_core::errors::Error::code()`. Generic `anyhow` errors without a typed filmkit error in the chain exit `1`.

Tested paths:

- `compile` on a nonexistent path → `io_error`-wrapped-in-anyhow → exit `1` (MVP limitation).
- `compile` on a project with unsupported `schema_version` → `SchemaVersionUnsupported` → exit `2`.
- `compile` on a project with `out < in` → `DurationInvalid` → exit `2`.
- `render` with `ffmpeg` missing → `FfmpegNotFound` (from `filmkit-ffmpeg::exec`) → exit `4`.
- `transcribe` with `GROQ_API_KEY` unset → `GroqAuthFailed` → exit `5`.

Tightening the first case so raw filesystem errors surface a `code=io_error` + exit `3` is tracked for a future task.
