# Getting Started

## Install

**macOS / Linux (shell installer):**

```bash
curl -LsSf https://github.com/lucasgrow/film-toolkit/releases/latest/download/filmkit-installer.sh | sh
```

**Homebrew (macOS):**

```bash
brew tap lucasgrow/filmkit
brew install filmkit
```

**From source:**

```bash
git clone https://github.com/lucasgrow/film-toolkit
cd film-toolkit
cargo install --path crates/filmkit
```

## Prerequisites

- **FFmpeg ≥ 6.0** on PATH. Verify: `ffmpeg -version`
- **Groq API key** for transcription: `export GROQ_API_KEY=gsk_...` or `filmkit config set groq.api_key gsk_...`

## First render

TBD — available after Phase 5 complete. Placeholder for flow: `filmkit new` → `filmkit add-clip` → `filmkit add-audio` → `filmkit render`.
