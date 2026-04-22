//! Subcommand implementations.
//!
//! Each subcommand is a thin adapter around `filmkit-core` + `filmkit-ffmpeg`.
//! `main.rs` dispatches by matching the parsed [`Command`] variant.

pub mod compile;
pub mod new;
pub mod render;

pub use compile::run as run_compile;
pub use new::run as run_new;
pub use render::run as run_render;
