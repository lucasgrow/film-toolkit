//! Kinetic caption generation: words + highlights + preset → ASS file.

pub mod builder;
pub mod chunker;
pub mod highlights;
pub mod preset;

#[cfg(test)]
mod tests;

pub use builder::build_ass;
pub use chunker::{Chunk, chunk_words};
pub use highlights::HighlightsFile;
pub use preset::{KineticPreset, load_preset, load_preset_file};
