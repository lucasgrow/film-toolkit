# Introduction

`filmkit` is a CapCut-level CLI video toolkit for agentic Short production.

## Design principles

- **Declarative:** describe what you want (`project.json`), not how to FFmpeg it.
- **Headless:** no browser, no GUI. Runs in CI, cron, agent loops.
- **Single render:** primitives mutate a project file; only `render` encodes, once, at the end. Maximum quality.
- **Composable:** templates + primitives. Reusable style presets.
- **Agnostic:** JSON in, MP4 out. Any tool, agent, or human can drive it.

## When to use `filmkit`

- Generating Shorts/Reels/TikToks from scripts programmatically
- Reproducible pipelines (same input → same output)
- Batch production (render 100 Shorts in parallel)
- Agent-driven workflows (LLM picks scenes, builds project.json, renders)

## When NOT to use `filmkit`

- Manual color grading (use DaVinci)
- Multi-camera complex edits (use Premiere/FCP)
- Real-time preview (this is headless)

## Status

🚧 Under development. See [CHANGELOG](https://github.com/lucasgrow/film-toolkit/blob/main/CHANGELOG.md).
