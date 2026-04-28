# Project Schema

A `project.json` file is the canonical input to `filmkit`. It fully describes one rendered video — canvas parameters, tracks, layers, external assets, and metadata.

## Philosophy

`project.json` is **declarative**: it describes *what* you want, not *how* to render it. The compiler translates it into an FFmpeg `filter_complex` graph. This means:

- **Single encode** — primitives that edit the project only mutate JSON. Only `filmkit render` encodes, once, at the end.
- **Reproducible** — same `project.json` + same source assets + same filmkit version = same MP4 bytes.
- **Diff-able** — `project.json` is plain text, friendly to `git diff` and code review.

## Schema version

The top-level `schema_version` field is versioned independently of the `filmkit` crate version. The current runtime accepts `"1.0"` only. Breaking changes bump the major version and are announced in the changelog.

## Top-level

```json
{
  "schema_version": "1.0",
  "name": "minimal",
  "canvas": { "width": 1080, "height": 1920, "fps": 30, "duration": 5.0, "background": "#000000" },
  "tracks": [ /* see Tracks */ ],
  "assets": { "fonts": [], "luts": [] },
  "metadata": { "author": "Lucas Faria" }
}
```

| Field            | Type           | Required | Description                                              |
|------------------|----------------|----------|----------------------------------------------------------|
| `schema_version` | string         | yes      | Must equal `"1.0"`.                                      |
| `name`           | string         | yes      | Human-readable name (used for error messages and logs).  |
| `canvas`         | Canvas         | yes      | Output parameters (see below).                           |
| `tracks`         | array<Track>   | yes      | Ordered list of tracks.                                  |
| `assets`         | Assets         | no       | External asset declarations.                             |
| `metadata`       | Metadata       | no       | Free-form descriptive fields.                            |

## Canvas

```json
{ "width": 1080, "height": 1920, "fps": 30, "duration": 5.0, "background": "#000000" }
```

- `width` / `height` — integer pixels.
- `fps` — integer frames per second.
- `duration` — total video length in seconds (float).
- `background` — fill color in `#RRGGBB` or `#RRGGBBAA` form. Shown wherever no layer covers the canvas.

## Tracks

A track is a named, ordered container of layers. Track order defines **z-index for video** (index 0 is the bottom-most layer, rendered first). Audio tracks are **mixed in parallel** regardless of order.

```json
{ "id": "main-video", "type": "video", "layers": [ /* see Layers */ ] }
```

- `id` — unique within the project. Audio ducking and other cross-layer references use this id.
- `type` — `"video"` or `"audio"`.
- `layers` — array of layers (see below).

## Layers

Layers are polymorphic and discriminated by a `"type"` field. Every layer has timing fields `in` and `out` (seconds on the canvas timeline).

Five layer types exist in v1.0:

| `type`        | Purpose                                                     |
|---------------|-------------------------------------------------------------|
| `clip`        | Video or image source with optional mask, motion, transform |
| `text`        | Static or timed text overlay (drawtext)                     |
| `subtitles`   | Burned subtitles from an external ASS/SRT file              |
| `audio`       | Audio track with optional ducking                           |
| `color`       | Solid color fill (background or overlay)                    |

Full field tables appear in later documentation passes. The Rust type definitions in [`crates/filmkit-core/src/schema/`](https://github.com/lucasgrow/film-toolkit/tree/main/crates/filmkit-core/src/schema) are the canonical source of truth.

### Example — minimal

```json
{
  "schema_version": "1.0",
  "name": "minimal",
  "canvas": { "width": 1080, "height": 1920, "fps": 30, "duration": 5.0, "background": "#000000" },
  "tracks": [
    {
      "id": "main",
      "type": "video",
      "layers": [
        { "type": "color", "value": "#FFFFFF", "in": 0.0, "out": 5.0 }
      ]
    }
  ]
}
```

### Example — clip with oval mask and Ken Burns

```json
{
  "type": "clip",
  "src": "clips/shot-01.mp4",
  "in": 0.0, "out": 4.0,
  "transform": { "x": 0, "y": 600, "scale": 1.0, "opacity": 1.0, "rotation": 0 },
  "mask": { "type": "oval", "width": 900, "height": 1100, "feather": 10 },
  "motion": { "type": "ken_burns", "zoom_from": 1.0, "zoom_to": 1.15, "pan": [0, 0, 0, -50] }
}
```

## Assets

Declares external resources used by layers, enabling validation before render.

```json
{ "fonts": ["Playfair Display Bold"], "luts": [] }
```

- `fonts` — font family names (resolved via fontconfig) or file paths (relative to project directory).
- `luts` — `.cube` LUT file paths. Not yet consumed by any layer type in v1.0.

## Metadata

Free-form fields. Not load-bearing for rendering.

```json
{
  "author": "Lucas Faria",
  "source": "LM IX,8,7-14",
  "created": "2026-04-17T12:00:00Z",
  "description": "Francisco e a prova do fogo"
}
```

## Timing conventions

All times are **seconds as floats**. Frames are computed as `time * fps` and rounded at render time. A layer is **active** for `in ≤ t < out`. The validator requires `out > in`, and `out ≤ canvas.duration` for all layers.

## Path resolution

All file paths in a layer (`clip.src`, `audio.src`, `subtitles.src`, `mask.png.src`, font file paths) are resolved **relative to the `project.json` file's directory**, not the current working directory. Absolute paths (starting with `/` or `~/`) are used as-is. Projects stay portable — move the folder, everything still resolves.

Output paths (`--out` flag on `filmkit render`) are resolved **relative to the current working directory**, following standard CLI conventions.

## Paths outside the project root

For security, paths that resolve outside the project root (after symlink canonicalization) are rejected with the `asset_outside_project` error code. User home and absolute system paths (explicitly typed by the user) are permitted.

## Related schemas

### `words.json`

`filmkit transcribe` emits a `WordsFile` (PRD Contract 2) with the same `schema_version` discipline as `project.json`. Consumed by `filmkit kinetic` to build ASS captions. Full details live in [Kinetic Captions](kinetic-captions.md); the Rust type lives at `crates/filmkit-core/src/schema/words.rs`.

### `edl.json` (Contract 9)

`filmkit edit` emits an `EdlFile` describing how a raw source should be cut: which ranges to keep and which to drop, with reasons. The Rust type lives at `crates/filmkit-core/src/schema/edl.rs`.

```rust
pub struct EdlFile {
    pub schema_version: String,        // "1.0"
    pub source_path: PathBuf,
    pub source_duration_s: f64,
    pub keep_ranges: Vec<KeepRange>,   // load-bearing
    pub cut_ranges: Vec<CutRange>,     // info-only
}

pub struct KeepRange { pub start_s: f64, pub end_s: f64 }

pub struct CutRange {
    pub start_s: f64,
    pub end_s: f64,
    pub reason: CutReason,
}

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

- `keep_ranges` are ordered by `start_s` and never overlap.
- For every `KeepRange`: `end_s > start_s`.
- All ranges live in `[0.0, source_duration_s]`.
- `cut_ranges` cover every gap between `keep_ranges` plus any leading/trailing silence; they are reproducible from `keep_ranges` + `source_duration_s` but kept verbatim so a human can audit each cut without rerunning the algorithm.

A canonical fixture lives at [`edl-canonical.json`](https://github.com/lucasgrow/film-toolkit/blob/main/crates/filmkit-core/tests/fixtures/schema/edl-canonical.json) and is locked by round-trip + snapshot tests in `crates/filmkit-core/src/schema/tests.rs`.

The downstream consumer (`filmkit edit-apply`, future) materializes each `KeepRange` as a `ClipLayer` with `src_in = start_s` and `src_out = end_s`, packing them onto a continuous canvas timeline. See [Editing](editing.md) for the workflow.

## Fixtures and round-trip tests

Four fixtures cover increasing levels of complexity and are used as round-trip and snapshot tests in `filmkit-core`:

- [`minimal.json`](https://github.com/lucasgrow/film-toolkit/blob/main/crates/filmkit-core/tests/fixtures/schema/minimal.json) — single color layer on a 1080×1920 canvas. Smallest valid project.
- [`all-layers.json`](https://github.com/lucasgrow/film-toolkit/blob/main/crates/filmkit-core/tests/fixtures/schema/all-layers.json) — exercises every layer type, every `Mask` variant (oval, rect, png), every `Motion`, both `Transition` kinds, and sidechain ducking.
- [`lfc-short.json`](https://github.com/lucasgrow/film-toolkit/blob/main/crates/filmkit-core/tests/fixtures/schema/lfc-short.json) — Learn From Christ structure (canvas preto + oval + top overlay + captions + narration + ducked trilha). Template for new Shorts.
- [`edl-canonical.json`](https://github.com/lucasgrow/film-toolkit/blob/main/crates/filmkit-core/tests/fixtures/schema/edl-canonical.json) — canonical EDL covering every `CutReason` variant. Locks Contract 9.

Any change to the schema types or serde configuration must keep these fixtures round-tripping. Snapshot tests live in `crates/filmkit-core/src/schema/snapshots/` and are updated with `cargo insta review`.
