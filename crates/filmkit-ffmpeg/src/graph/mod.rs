//! Render Graph: the intermediate model between a [`FlatProject`] and the
//! FFmpeg `filter_complex` string.
//!
//! A [`RenderGraph`] is a directed acyclic graph where nodes are effect
//! operations ([`Op`]) and edges are named media streams. The emit stage
//! walks the graph and produces an ffmpeg-compatible filter spec.
//!
//! [`FlatProject`]: filmkit_core::ir::FlatProject

mod edge;
mod node;
mod stream;

pub use edge::Edge;
pub use node::{FadeType, Node, Op};
pub use stream::{InputFile, RenderGraph, StreamLabel};
