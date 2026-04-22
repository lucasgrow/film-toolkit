//! FFmpeg subprocess execution.
//!
//! [`run_render`] builds the final `ffmpeg` command from a [`RenderGraph`],
//! spawns it, parses progress events from stderr, and returns [`RenderResult`]
//! once the output file is written.

mod events;
mod progress;
mod runner;

pub use events::{Event, RenderResult};
pub use runner::{Error, Result, ffmpeg_binary, run_render};
