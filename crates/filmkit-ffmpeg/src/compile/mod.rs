//! IR → [`RenderGraph`] compiler.
//!
//! This module walks a [`FlatProject`] and builds an equivalent render graph,
//! preserving track z-order and producing the `output_video` / `output_audio`
//! stream labels consumed by the emit stage.

mod audio;
pub(crate) mod emit;
mod mask;
mod video;

#[cfg(test)]
mod tests;

use filmkit_core::ir::FlatProject;
use filmkit_core::schema::TrackKind;

use crate::graph::{InputFile, Node, Op, RenderGraph, StreamLabel};

pub use emit::emit_filter_complex;

/// Compiles a [`FlatProject`] into a [`RenderGraph`].
pub fn compile(ir: &FlatProject) -> RenderGraph {
    let mut builder = GraphBuilder::new(ir);
    let base = builder.emit_base_canvas();
    let mut current_video = base;
    for track in &ir.tracks {
        if matches!(track.kind, TrackKind::Video) {
            current_video = builder.emit_video_track(track, current_video);
        }
    }
    let audio_streams = builder.emit_audio_tracks(&ir.tracks);
    let output_audio = builder.finalize_audio(audio_streams);

    RenderGraph {
        inputs: builder.inputs,
        nodes: builder.nodes,
        output_video: current_video,
        output_audio,
    }
}

/// Shared state used while constructing the graph.
pub(crate) struct GraphBuilder<'a> {
    pub(crate) ir: &'a FlatProject,
    pub(crate) inputs: Vec<InputFile>,
    pub(crate) nodes: Vec<Node>,
    counter: usize,
}

impl<'a> GraphBuilder<'a> {
    fn new(ir: &'a FlatProject) -> Self {
        Self {
            ir,
            inputs: Vec::new(),
            nodes: Vec::new(),
            counter: 0,
        }
    }

    /// Mint a fresh stream label.
    pub(crate) fn next_label(&mut self, hint: &str) -> StreamLabel {
        self.counter += 1;
        format!("{hint}_{}", self.counter)
    }

    /// Register an `-i` input and return its FFmpeg video/audio stream labels.
    ///
    /// Relative `path`s are resolved against `ir.project_root` so the
    /// subprocess can find the file regardless of CWD.
    pub(crate) fn add_input(
        &mut self,
        path: std::path::PathBuf,
        src_in: Option<f64>,
        src_out: Option<f64>,
    ) -> usize {
        let index = self.inputs.len();
        let resolved = if path.is_absolute() {
            path
        } else {
            self.ir.project_root.join(&path)
        };
        self.inputs.push(InputFile {
            index,
            path: resolved,
            src_in,
            src_out,
        });
        index
    }

    pub(crate) fn push_node(
        &mut self,
        id: impl Into<String>,
        op: Op,
        inputs: Vec<StreamLabel>,
        outputs: Vec<StreamLabel>,
    ) -> Node {
        let node = Node {
            id: id.into(),
            op,
            inputs,
            outputs,
        };
        self.nodes.push(node.clone());
        node
    }

    fn emit_base_canvas(&mut self) -> StreamLabel {
        let label = self.next_label("bg");
        let canvas = &self.ir.canvas;
        self.push_node(
            "base_canvas",
            Op::ColorSrc {
                color: canvas.background.clone(),
                width: canvas.width,
                height: canvas.height,
                fps: canvas.fps,
                duration: canvas.duration,
            },
            vec![],
            vec![label.clone()],
        );
        label
    }
}
