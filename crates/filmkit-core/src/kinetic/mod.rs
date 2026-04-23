//! Kinetic caption generation: words + highlights + preset → ASS file.

pub mod builder;
pub mod chunker;
pub mod highlights;
pub mod preset;
pub mod script;
pub mod script_builder;
pub mod script_init;

#[cfg(test)]
mod tests;

pub use builder::build_ass;
pub use chunker::{Chunk, chunk_words};
pub use highlights::HighlightsFile;
pub use preset::{KineticPreset, load_preset, load_preset_file};
pub use script::{
    Animation, CaptionsScript, Chunk as ScriptChunk, DisplayMode, ScriptWord, WordStyle,
};
pub use script_builder::render_script;
pub use script_init::init_script;
