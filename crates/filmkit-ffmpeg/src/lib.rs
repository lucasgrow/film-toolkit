//! FFmpeg filter_complex compiler and subprocess executor for filmkit.

#![deny(missing_docs)]

pub mod compile;
pub mod graph;

pub use compile::{compile, emit_filter_complex};
