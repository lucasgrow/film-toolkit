use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::layer::Layer;
use super::mask::Mask;
use super::motion::Motion;
use super::transform::Transform;
use super::transition::Transition;

/// Top-level `project.json` document.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Project {
    /// Schema version. Only `"1.0"` is accepted by the current runtime.
    pub schema_version: String,
    /// Human-readable project name.
    pub name: String,
    /// Output canvas (resolution, framerate, duration, background).
    pub canvas: Canvas,
    /// Ordered list of tracks. Index 0 is the bottom-most video track; audio tracks
    /// are mixed in parallel regardless of order.
    pub tracks: Vec<Track>,
    /// External asset declarations (fonts, LUTs) used for validation.
    #[serde(default)]
    pub assets: Assets,
    /// Free-form metadata for humans and tooling.
    #[serde(default)]
    pub metadata: Metadata,
}

/// Output canvas parameters.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Canvas {
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
    /// Frames per second for the output encode.
    pub fps: u32,
    /// Total duration in seconds.
    pub duration: f64,
    /// Background fill color as `#RRGGBB` or `#RRGGBBAA`.
    pub background: String,
}

/// A named, ordered container of layers.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Track {
    /// Identifier (must be unique within the project).
    pub id: String,
    /// Video or audio track kind.
    #[serde(rename = "type")]
    pub kind: TrackKind,
    /// Ordered layers within this track.
    pub layers: Vec<Layer>,
}

/// Track kind discriminator.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TrackKind {
    /// Video/image layers composited in track order.
    Video,
    /// Audio layers mixed in parallel.
    Audio,
}

/// Video or image clip layer.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct ClipLayer {
    /// Optional identifier for referencing this layer.
    pub id: Option<String>,
    /// Path to the source media (relative to the project directory).
    pub src: PathBuf,
    /// Start time in seconds on the canvas timeline.
    #[serde(rename = "in")]
    pub in_time: f64,
    /// End time in seconds (must be `> in_time`).
    pub out: f64,
    /// Optional start trim inside the source file.
    #[serde(default)]
    pub src_in: Option<f64>,
    /// Optional end trim inside the source file.
    #[serde(default)]
    pub src_out: Option<f64>,
    /// Affine transform applied before compositing.
    #[serde(default)]
    pub transform: Transform,
    /// Optional alpha mask.
    #[serde(default)]
    pub mask: Option<Mask>,
    /// Optional motion (e.g. Ken Burns).
    #[serde(default)]
    pub motion: Option<Motion>,
    /// In-transition at `in_time`.
    #[serde(default)]
    pub in_transition: Option<Transition>,
    /// Out-transition before `out`.
    #[serde(default)]
    pub out_transition: Option<Transition>,
}

/// External asset declarations used for validation.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
pub struct Assets {
    /// Font family names or file paths referenced by `TextLayer`s.
    #[serde(default)]
    pub fonts: Vec<String>,
    /// LUT file paths (`.cube`) referenced by color-grading (future) operations.
    #[serde(default)]
    pub luts: Vec<PathBuf>,
}

/// Human- and tooling-facing metadata. No fields are load-bearing for rendering.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
pub struct Metadata {
    /// Author name or handle.
    #[serde(default)]
    pub author: Option<String>,
    /// Source reference (URL, citation, script path).
    #[serde(default)]
    pub source: Option<String>,
    /// ISO-8601 creation timestamp.
    #[serde(default)]
    pub created: Option<String>,
    /// Free-form description.
    #[serde(default)]
    pub description: Option<String>,
}
