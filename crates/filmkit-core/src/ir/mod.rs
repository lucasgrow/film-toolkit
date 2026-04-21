//! Flat intermediate representation (IR) consumed by the FFmpeg compiler.
//!
//! The IR is produced from a [`Project`] after schema validation and path
//! resolution. It is intentionally close to the schema — the compiler does
//! the heavy lifting of turning tracks into an FFmpeg filter graph.

mod flat;

#[cfg(test)]
mod tests;

pub use flat::{FlatLayer, FlatProject, FlatTrack, from_project};
