//! `project.json` schema types (Contract 1).
//!
//! Every struct derives `Serialize + Deserialize + JsonSchema + Clone + Debug + PartialEq`
//! so projects round-trip losslessly and can emit a canonical JSON Schema for docs.

mod edl;
mod layer;
mod mask;
mod motion;
mod project;
mod transform;
mod transition;
mod words;

#[cfg(test)]
mod tests;

pub use edl::{CutRange, CutReason, EdlFile, KeepRange};
pub use layer::{
    AudioLayer, ColorLayer, Duck, Layer, Stroke, SubtitlesLayer, TextAlign, TextLayer,
    TextPosition, TextStyle,
};
pub use mask::Mask;
pub use motion::Motion;
pub use project::{Assets, Canvas, ClipLayer, Metadata, Project, Track, TrackKind};
pub use transform::Transform;
pub use transition::Transition;
pub use words::{Segment, Word, WordsFile};
