#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT=${1:-$ROOT/tests/fixtures}
mkdir -p "$OUT"

# 1-second black clip, 1080x1920 @ 30fps
ffmpeg -y -f lavfi -i color=black:s=1080x1920:r=30:d=1 \
  -c:v libx264 -pix_fmt yuv420p -crf 18 "$OUT/clip-1s.mp4" 2>&1 | tail -2

# 1-second silent audio, mono 16kHz
ffmpeg -y -f lavfi -i anullsrc=r=16000:cl=mono -t 1 "$OUT/audio-1s.wav" 2>&1 | tail -2

# 1-second 440Hz sine wave
ffmpeg -y -f lavfi -i sine=frequency=440:sample_rate=16000:duration=1 "$OUT/audio-1s-music.wav" 2>&1 | tail -2

echo "Fixtures written to $OUT"
ls -la "$OUT"
