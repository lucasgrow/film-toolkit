# Templates

A template is a `project.json`-shaped JSON document with placeholders. Paired with a `slots.json`, it expands to a fully-specified `project.json` ready to render.

Use templates for reusable Short formats (Learn From Christ, TikTok karaoke, Instagram Reel), so authoring a new Short only means filling slots.

## Placeholders

### Scalar — `$slot.name`

A string equal to `"$slot.<name>"` is replaced by the value at `slots["<name>"]`. Type is preserved — if the slot is a number, the expansion is a number; if it is an array, an array.

```json
// template
{ "value": "$slot.hook_text" }

// slots
{ "hook_text": "UM FRADE ENTROU SOZINHO" }

// expanded
{ "value": "UM FRADE ENTROU SOZINHO" }
```

Nested paths work: `$slot.metadata.author` resolves `slots.metadata.author`.

### Array expansion — `$for_each`

An object with exactly three keys `$for_each`, `as`, `template` expands into an array. Each entry of the source array is bound to a local name; the inner template is expanded once per entry.

```json
// template
{
  "$for_each": "$slot.clips",
  "as": "c",
  "template": { "type": "clip", "src": "$c.src", "in": "$c.in", "out": "$c.out" }
}

// slots
{
  "clips": [
    { "src": "shot-01.mp4", "in": 0.0, "out": 4.0 },
    { "src": "shot-02.mp4", "in": 4.0, "out": 9.0 }
  ]
}

// expanded
[
  { "type": "clip", "src": "shot-01.mp4", "in": 0.0, "out": 4.0 },
  { "type": "clip", "src": "shot-02.mp4", "in": 4.0, "out": 9.0 }
]
```

`$for_each` can be nested inside arrays, objects, or other `$for_each` blocks.

## Errors

- `template_slot_missing` — placeholder `$slot.X` references a key absent from `slots.json`.
- `schema_invalid` — `$for_each` missing `as` or `template` fields, or source slot is not an array.

## Worked example: Learn From Christ

The canonical template ships in the repository root:

- Template: [`templates/lfc-short.json`](https://github.com/lucasgrow/film-toolkit/blob/main/templates/lfc-short.json)
- Example slots: [`crates/filmkit-core/tests/fixtures/templates/lfc-slots.json`](https://github.com/lucasgrow/film-toolkit/blob/main/crates/filmkit-core/tests/fixtures/templates/lfc-slots.json)

Resolution order for `--template NAME` (first match wins):

1. `FILMKIT_TEMPLATES_DIR/<name>.json`
2. `./templates/<name>.json`
3. `~/.config/filmkit/templates/<name>.json`
4. Built-ins (`lfc-short` for now)

Render with:

```bash
filmkit render --template lfc-short --slots slots.json --out final.mp4
```

Round-trip + validation tests in `crates/filmkit-core/src/ir/tests.rs` lock the expanded output via insta snapshots.

Typical slots:

```json
{
  "name": "francisco-sultan",
  "duration": 37.0,
  "hook_text": "UM FRADE ENTROU SOZINHO\n…",
  "narration": "audio/narr.mp3",
  "trilha": "audio/trilha.mp3",
  "ass_file": "captions.ass",
  "clips": [
    { "src": "clips/shot-01.mp4", "in": 0.0, "out": 4.0 },
    { "src": "clips/shot-02.mp4", "in": 4.0, "out": 9.0 }
  ]
}
```

Rendered with `filmkit render --template lfc-short --slots slots.json --out final.mp4` (CLI wiring in Phase 6).
