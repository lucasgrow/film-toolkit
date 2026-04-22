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

## Next

Task-21 adds the ASS builder and the `lfc` / `tiktok` / `minimal` presets; task-22 wires `filmkit kinetic` as the CLI entry point.
