# Kinetic Captions

Kinetic captions are word-by-word animated subtitles with optional keyword highlighting. `filmkit` produces them in two stages:

1. **Transcribe** — `filmkit transcribe` (task-20) sends audio to Groq Whisper and saves a `words.json` (PRD Contract 2).
2. **Render** — `filmkit kinetic` (task-22) combines `words.json` + `highlights.json` + a preset to produce an ASS file that `filmkit add-subtitles` can burn into a video.

## Transcription

The Groq client (`filmkit_ai::GroqClient`) wraps the OpenAI-compatible `/v1/audio/transcriptions` endpoint. It requests `timestamp_granularities=[word, segment]` and parses the response into a [`WordsFile`](../../crates/filmkit-core/src/schema/words.rs) with stable indices into the `words` array.

Authentication uses `GROQ_API_KEY` from the environment. The client's `Debug` impl redacts the key so it never leaks into logs or panic messages; we also strip `GROQ_API_KEY` from the FFmpeg subprocess env (see `render-pipeline.md`).

Supported models (passed via `--model`):

- `whisper-large-v3-turbo` — default, fast and accurate for multilingual speech.
- `whisper-large-v3` — legacy alias, available while Groq keeps it alive.

## `words.json` schema

```json
{
  "schema_version": "1.0",
  "language": "pt",
  "audio_path": "audio/narr.mp3",
  "audio_duration_s": 37.5,
  "model": "whisper-large-v3-turbo",
  "words": [
    {"idx": 0, "word": "Em", "start": 0.0, "end": 0.12, "confidence": 0.98}
  ],
  "segments": [
    {"idx": 0, "text": "Em 1219…", "start": 0.0, "end": 3.5, "word_range": [0, 6]}
  ]
}
```

`word_range` is half-open — `[start, end_exclusive)` — matching slice semantics.

## ASS builder

`filmkit_core::kinetic::build_ass(words, highlights, preset, width, height)` emits a minimal valid ASS file.

Per-word events: one `Dialogue` per word, timed `[word.start, word.end]`, with the current word optionally scaled up (e.g. `{\fscx120\fscy120}` for the tiktok preset) and recoloured when it matches a highlight or carries the preset's current-word colour.

Per-chunk layout: the chunker groups words using the preset's `layout.*` rules — `max_words_per_line`, `max_chars_per_line`, `max_chunk_duration_s`, sentence boundaries (if `break_on_sentence`). Chunks shorter than `min_chunk_duration_s` are merged with the next chunk to avoid flicker.

## Presets

Three built-ins ship today (`crates/filmkit-core/src/kinetic/presets/*.toml`):

| Preset   | Vibe                                                    | Current-word scale |
|----------|---------------------------------------------------------|--------------------|
| `lfc`    | Learn From Christ — serif, bottom-third, yellow keyword | 1.0                |
| `tiktok` | Bold sans-serif ALL-CAPS, centered, oversized active    | 1.2                |
| `minimal`| White text with yellow current word, bottom placement   | 1.0                |

Pick one with `--style NAME` on `filmkit kinetic`, or pass `--style-file custom.toml` for a bespoke preset.

## `highlights.json` schema

```json
{
  "schema_version": "1.0",
  "highlights": {
    "yellow": ["fogueira", "sozinho", "medo"],
    "red": ["falsa"]
  },
  "phrases": { "yellow": ["não sobreviveria"] }
}
```

Matching is case-insensitive and strips punctuation. A word listed under `highlights.<color>` paints it in the preset's `colors.<color>` value (ASS `&HBBGGRR&` form emitted automatically).

## CLI (task-22)

`filmkit kinetic words.json highlights.json --style lfc --out captions.ass` builds the file. Markdown emphasis in a script (`**fogueira**`) can substitute for `highlights.json` via `--from-markdown script.md` — that pathway is wired in task-22.
