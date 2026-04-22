use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `words.json` — the canonical intermediate between transcription and kinetic
/// caption generation (PRD Contract 2).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct WordsFile {
    /// Must equal `"1.0"` for the current runtime.
    pub schema_version: String,
    /// ISO 639-1 language code (best-effort; `"unknown"` if undetected).
    pub language: String,
    /// Path to the source audio (relative to the working directory at the
    /// time of transcription).
    pub audio_path: PathBuf,
    /// Full audio duration in seconds.
    pub audio_duration_s: f64,
    /// Whisper model identifier (e.g. `whisper-large-v3-turbo`).
    pub model: String,
    /// Every word emitted by the transcriber, in order.
    pub words: Vec<Word>,
    /// Sentence-level segments; each references a range of [`Word::idx`] values.
    pub segments: Vec<Segment>,
}

/// One word with precise timestamps.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Word {
    /// Zero-based index, matches the containing segment's `word_range`.
    pub idx: usize,
    /// Raw text of the word as emitted by Whisper.
    pub word: String,
    /// Start time in seconds.
    pub start: f64,
    /// End time in seconds.
    pub end: f64,
    /// Model confidence, range `[0.0, 1.0]`. `0.0` if the transcriber does
    /// not expose a score.
    pub confidence: f64,
}

/// A sentence-level segment.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Segment {
    /// Segment index.
    pub idx: usize,
    /// Full text of the segment.
    pub text: String,
    /// Start time in seconds.
    pub start: f64,
    /// End time in seconds.
    pub end: f64,
    /// Half-open range `[start_idx, end_idx_exclusive)` into the [`WordsFile::words`] vector.
    pub word_range: [usize; 2],
}
