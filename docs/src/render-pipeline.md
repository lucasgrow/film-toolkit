# Render Pipeline

The render pipeline turns a validated `project.json` into a rendered MP4 via five internal stages.

```
project.json
    ↓ parse (serde_json)
Project (AST)
    ↓ validate (validate_project)
    ↓ resolve paths (validate_and_resolve_paths)
    ↓ flatten (ir::from_project)
FlatProject (IR)
    ↓ compile (filmkit-ffmpeg, task-11)
RenderGraph
    ↓ emit (task-11)
FFmpeg filter_complex string
    ↓ execute (filmkit-ffmpeg, task-13)
output.mp4
```

## Stage 1 — Parse

`serde_json::from_str` turns the raw JSON into a [`Project`](./schema.md) AST. Failure here is reported with the `schema_invalid` code (serde error messages are preserved).

## Stage 2 — Validate

`filmkit_core::validate::validate_project` runs structural checks without filesystem access:

- `schema_version` matches the runtime.
- `canvas.duration > 0`.
- Every track has at least one layer.
- Every layer satisfies `out > in` and `out <= canvas.duration`.

## Stage 3 — Resolve paths

`validate_and_resolve_paths` canonicalizes the project root (directory containing `project.json`) and, for every layer that references a file (`clip.src`, `audio.src`, `subtitles.src`, PNG mask), resolves the path and checks it exists. Paths resolving outside the project root or user home are rejected with `asset_outside_project`.

## Stage 4 — Flatten (IR)

`filmkit_core::ir::from_project` produces a [`FlatProject`] — the same data as the AST but with:

- Synthesized stable layer ids (for layers with no `id` field, uses `<track_id>[<idx>]`).
- Z-indexed tracks (index 0 is bottom-most video).
- Project root stored as an absolute `PathBuf` for downstream consumers.

## Stage 5 — Compile (Phase 3, task-11)

The compiler in `filmkit-ffmpeg` translates the IR into a [`RenderGraph`] (defined in task-10) — a DAG where nodes are effect operations and edges are labelled media streams. Types live at [`crates/filmkit-ffmpeg/src/graph/`](https://github.com/lucasgrow/film-toolkit/tree/main/crates/filmkit-ffmpeg/src/graph):

- `Node` — one filter invocation with `inputs` and `outputs` stream labels.
- `Op` — the filter operation itself. Current set covers video (scale, crop, pad, overlay, format, setsar, trim, setpts, zoompan, alphamerge, geq oval, drawtext, subtitles, color source, fade, xfade) and audio (atrim, asetpts, volume, afade, sidechaincompress, amix).
- `InputFile` — one `-i` argument with optional `-ss`/`-to` trim.
- `RenderGraph` — the assembled DAG with its final `output_video` / `output_audio` stream labels.

### Compiler

`filmkit_ffmpeg::compile::compile(&FlatProject) -> RenderGraph` walks the IR and emits one node per effect. Layout:

- `compile::video` — per-layer video emission (`clip`, `text`, `subtitles`, `color`).
- `compile::audio` — per-layer audio emission + final `amix`.
- `compile::mask` — oval / rect / png mask application.
- `compile::emit::emit_filter_complex(&RenderGraph) -> String` — serialises the graph into an FFmpeg `filter_complex` string.

Open items pinned for later tasks:

- Feathered masks currently render with hard edges; a `boxblur` pass lands once snapshot-tested in task-12.
- PNG masks are accepted at the schema layer but not yet compiled.
- Sidechain ducking (`Op::SidechainCompress`) is defined but not yet wired into `compile::audio` — waiting on task-13 executor to validate the graph end-to-end.
- Font resolution is a placeholder: `compile::video::resolve_font` just wraps the name in a `PathBuf`. Task-16 replaces it with a fontconfig lookup.

### Compiler tests

`crates/filmkit-ffmpeg/src/compile/tests.rs` locks the emitted `filter_complex` via insta snapshots on five representative IRs:

- `color_only` — solid-color canvas baseline.
- `clip_oval_ken_burns` — clip with oval mask and Ken Burns motion.
- `text_only` — persistent drawtext overlay.
- `subtitles` — external ASS burn-in.
- `audio_with_duck` — voice + music tracks with ducking metadata.

Plus adversarial string tests for `escape_drawtext` (colons, quotes, percent signs, brackets, commas, backslashes, newlines).

## Stage 6 — Execute

`filmkit_ffmpeg::exec::run_render` builds the final `ffmpeg` command from a [`RenderGraph`], spawns it via tokio, and streams structured events:

- `exec::events::Event` — `Start` / `Compile` / `Ffmpeg` / `Done` tagged union, serialisable to NDJSON.
- `exec::progress::parse_line` — turns ffmpeg stderr lines (`frame= 210 fps= 25 time=00:00:07.00 …`) into structured progress ticks (fps + time in seconds).
- `exec::runner::run_render` — orchestrates the whole thing. Invokes ffmpeg with `-y -nostdin -hide_banner`, passes the emitted `filter_complex`, maps `output_video` / `output_audio`, and encodes to H.264 + AAC.

Security:

- `GROQ_API_KEY` is stripped from the child's environment before spawn — ffmpeg never sees it.
- Non-UTF-8 input paths are rejected at the boundary.
- A non-zero exit returns `Error::EncodeFailed` with the last ~4 KB of stderr preserved for debugging.

Binary resolution respects `FILMKIT_FFMPEG`; absent, falls back to `ffmpeg` on `PATH`.

Output mapping distinguishes bare streams (`0:a` → `-map 0:a`) from filter-graph labels (`fill_out_3` → `-map [fill_out_3]`). This allows a trivial audio path (no processing filters) to pass straight through to the encoder without FFmpeg complaining that the label doesn't exist.

### Integration tests

`crates/filmkit-ffmpeg/tests/integration.rs` constructs `FlatProject`s in Rust and drives the full compile → execute path against real ffmpeg fixtures (`tests/fixtures/{clip,audio}-1s.*`). `render_color_canvas_produces_valid_mp4` verifies the resulting MP4 via `ffprobe` (dimensions, duration). Run with `cargo test --test integration`.

### Input path resolution

`compile::GraphBuilder::add_input` resolves relative `src` paths against `ir.project_root` before adding them to the ffmpeg input list. This lets projects reference assets as `audio.mp3` or `clips/shot-01.mp4` — the subprocess always sees absolute paths and works regardless of CWD. Absolute `src` paths are passed through unchanged. The same rule applies to the subtitles filter's `src` (resolved inside `compile::video::emit_subtitles_layer`).

### Oval mask alpha plane

`compile::mask::emit_oval` generates a canvas-sized alpha plane so `alphamerge` can consume it alongside the source clip (FFmpeg requires matching resolutions). The oval itself is positioned with half-extents `(oval_w/2, oval_h/2)` centred on the canvas. Feather is carried in the IR but still emits hard edges on the MVP path.

### MVP acceptance path

`task-24` provides a synthetic minimal project exercising the full pipeline (color canvas + audio) on any FFmpeg. `task-25` adds the LFC-structure fixture (oval-masked clip + ducked audio + subtitles) as a feature-gated test (`--features visual`) because the subtitles filter requires libass — Homebrew's default ffmpeg build lacks it, but Ubuntu CI runners have it. `.github/workflows/visual.yml` runs the L4 suite nightly on ubuntu-latest.

## Stage 6 — Execute (Phase 3, task-13)

A subprocess wrapper around `ffmpeg` feeds the filter graph, parses progress from stderr, and emits NDJSON events. Not yet implemented.

## Design principle — single encode

Primitives that edit a project (`filmkit add-clip`, `filmkit add-text`, …) only mutate the JSON on disk. Only `filmkit render` encodes, and it does so **exactly once** per invocation. This preserves maximum quality (no re-encode chain) and makes iteration cheap (regenerate the JSON, re-render).
