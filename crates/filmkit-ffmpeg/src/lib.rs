//! FFmpeg filter_complex compiler and subprocess executor for filmkit.

#![deny(missing_docs)]

pub mod compile;
pub mod exec;
pub mod graph;

pub use compile::{compile, emit_filter_complex};
pub use exec::{Event, RenderResult, run_render};
