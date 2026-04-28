//! `edl.json` — Edit Decision List (PRD Contract 9).
//!
//! Produced by `filmkit edit` from a [`WordsFile`](super::WordsFile) by
//! detecting filler words and silence gaps. Consumed by future `filmkit
//! edit-apply` to materialize keep ranges as `ClipLayer`s on a `project.json`.
//!
//! `keep_ranges` is load-bearing (the actual cut decisions). `cut_ranges` is
//! informative — it explains every dropped slice with its [`CutReason`] so a
//! human can audit the edit without reverse-engineering the gaps.

use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Top-level `edl.json` document.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct EdlFile {
    /// Must equal `"1.0"` for the current runtime.
    pub schema_version: String,
    /// Path to the source media (relative to the working directory at edit time).
    pub source_path: PathBuf,
    /// Full source duration in seconds.
    pub source_duration_s: f64,
    /// Ranges to keep, in source timeline order, no overlap.
    pub keep_ranges: Vec<KeepRange>,
    /// Ranges that were dropped, with reason. Informative; not load-bearing.
    #[serde(default)]
    pub cut_ranges: Vec<CutRange>,
}

/// A slice of the source kept in the edit.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct KeepRange {
    /// Start time in seconds (inclusive) on the source timeline.
    pub start_s: f64,
    /// End time in seconds (exclusive) on the source timeline.
    pub end_s: f64,
}

/// A slice of the source dropped from the edit.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct CutRange {
    /// Start time in seconds (inclusive) on the source timeline.
    pub start_s: f64,
    /// End time in seconds (exclusive) on the source timeline.
    pub end_s: f64,
    /// Why this range was dropped.
    pub reason: CutReason,
}

/// Reason a [`CutRange`] was dropped.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CutReason {
    /// Inter-word silence longer than the threshold.
    Silence,
    /// A filler word matched the active filler set.
    Filler {
        /// The matched word (raw, as emitted by the transcriber).
        word: String,
    },
    /// Silence at the head of the source before the first word.
    LeadingSilence,
    /// Silence at the tail of the source after the last word.
    TrailingSilence,
    /// Range was shorter than `min_keep_s`, dropped after silence/filler pass.
    BelowMinKeep,
}
