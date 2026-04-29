//! Subcommand implementations.
//!
//! Each subcommand is a thin adapter around `filmkit-core` + `filmkit-ffmpeg`.
//! `main.rs` dispatches by matching the parsed [`Command`] variant.

pub mod add_audio;
pub mod add_clip;
pub mod add_subtitles;
pub mod add_text;
pub mod captions;
pub mod compile;
pub mod edit;
pub mod edit_apply;
pub mod kinetic;
pub mod markdown_extract;
pub mod new;
pub mod project_io;
pub mod render;
pub mod transcribe;

pub use add_audio::run as run_add_audio;
pub use add_clip::run as run_add_clip;
pub use add_subtitles::run as run_add_subtitles;
pub use add_text::run as run_add_text;
pub use captions::run as run_captions;
pub use compile::run as run_compile;
pub use edit::run as run_edit;
pub use edit_apply::run as run_edit_apply;
pub use kinetic::run as run_kinetic;
pub use new::run as run_new;
pub use render::run as run_render;
pub use transcribe::run as run_transcribe;
