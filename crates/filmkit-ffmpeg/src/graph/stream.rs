use std::path::PathBuf;

use super::node::Node;

/// A labelled stream flowing between [`Node`]s.
///
/// FFmpeg filter graphs refer to streams by bracketed names like `[0:v]` or
/// `[mainvideo]`. We store the label without the brackets and render them at
/// emit time.
pub type StreamLabel = String;

/// A single source passed to FFmpeg as `-i <path>`.
#[derive(Debug, Clone)]
pub struct InputFile {
    /// 0-based input index; used in stream labels such as `[0:v]`.
    pub index: usize,
    /// Path to the source media file.
    pub path: PathBuf,
    /// Optional `-ss` trim (seconds) applied before `-i`.
    pub src_in: Option<f64>,
    /// Optional `-to` trim (seconds) applied before `-i`.
    pub src_out: Option<f64>,
}

/// The complete render graph emitted by the compiler.
#[derive(Debug, Clone, Default)]
pub struct RenderGraph {
    /// Input files in declaration order; the index matches stream labels.
    pub inputs: Vec<InputFile>,
    /// Effect nodes in topologically sorted order.
    pub nodes: Vec<Node>,
    /// Label of the final video stream to `-map`.
    pub output_video: StreamLabel,
    /// Label of the final audio stream to `-map` (may be a silent/null source).
    pub output_audio: StreamLabel,
}
