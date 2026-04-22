//! NDJSON event types emitted during execution.
//!
//! The shape follows Contract 5 of the PRD — every event has a `v: 1` marker
//! plus an `event` discriminator.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A single progress event.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// Execution started.
    Start {
        /// Schema version for this stream.
        v: u32,
        /// Operation name (`render`, `transcribe`, …).
        op: String,
        /// Source project path, if any.
        #[serde(skip_serializing_if = "Option::is_none")]
        project: Option<PathBuf>,
    },
    /// Compiler stage progress.
    Compile {
        /// Always 1.
        v: u32,
        /// Stage name (`ast`, `ir`, `graph`).
        stage: String,
        /// Percent complete within the compile phase.
        pct: u32,
    },
    /// FFmpeg encoding progress.
    Ffmpeg {
        /// Always 1.
        v: u32,
        /// Stage name (typically `encode`).
        stage: String,
        /// Overall percent complete.
        pct: u32,
        /// Current encoding frames per second.
        #[serde(skip_serializing_if = "Option::is_none")]
        fps: Option<u32>,
        /// Remaining seconds estimate.
        #[serde(skip_serializing_if = "Option::is_none")]
        eta_s: Option<u32>,
    },
    /// Execution completed successfully.
    Done {
        /// Always 1.
        v: u32,
        /// Path of the rendered output.
        output: PathBuf,
        /// Output duration in seconds.
        duration_s: f64,
        /// Output size in bytes.
        size_bytes: u64,
    },
}

/// Summary of a successful render, returned by [`run_render`].
#[derive(Debug, Clone)]
pub struct RenderResult {
    /// Output path.
    pub output: PathBuf,
    /// Output size in bytes.
    pub size_bytes: u64,
}
