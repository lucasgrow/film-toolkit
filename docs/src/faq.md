# FAQ

Common issues surfaced during v0.1.0 execution.

## FFmpeg version mismatch

**Symptom.** `filmkit render` exits `1` with `ffmpeg version too old`, or an older ffmpeg crashes on `subtitles`/`xfade` filters.

**Cause.** filmkit targets FFmpeg ≥ 6.0 for stable `xfade`, reliable `subtitles` with `fontsdir`, and modern `zoompan` behaviour.

**Fix.** `brew install ffmpeg` / `apt install ffmpeg` / set `FILMKIT_FFMPEG` to a newer binary.

## Groq API key not set

**Symptom.** `filmkit transcribe` exits `5` with `groq_auth_failed`.

**Fix.** `export GROQ_API_KEY=gsk_…` or `filmkit config set groq.api_key gsk_…`. The API key is redacted from every log path (filmkit's `Debug` impl, ffmpeg subprocess env, NDJSON events).

## Missing font

**Symptom.** `drawtext` falls back to a system default or `filmkit render` fails with `missing_asset` for a font file.

**Cause.** Font resolution is a v0.1.0 placeholder — font family names are passed to FFmpeg verbatim, file paths are resolved relative to the project.

**Workaround.** Declare fonts as paths (`"font": "assets/Playfair.ttf"`) until fontconfig integration lands.

## Output path conflicts

**Symptom.** `filmkit render` refuses to overwrite an existing `--out`.

**Fix.** Pass `--force` to allow overwrite. `filmkit` never overwrites without the flag to protect accidental re-renders.

## Subtitles filter missing on macOS

**Symptom.** FFmpeg reports `No option name near '<path>.ass'` when running the LFC fixture.

**Cause.** Homebrew's default `ffmpeg` formula is built without libass, so the `subtitles` filter is absent.

**Fix.** Rebuild ffmpeg with `--enable-libass` or rely on the L4 visual regression job on Ubuntu (which ships libass by default).

## `alphamerge` produces empty output

**Symptom.** `filmkit render` returns success but produces a 48-byte MP4 after a clip + oval mask.

**Cause.** `alphamerge` requires both inputs to have identical resolutions. Historical versions of `compile::mask` emitted alpha at the mask's own dimensions rather than canvas dimensions.

**Fix.** Fixed in v0.1.0 via `GeqOval { plane_w, plane_h, oval_w, oval_h }`. Regenerate cached intermediates with `filmkit cache clean` if upgrading from a pre-release checkout.
