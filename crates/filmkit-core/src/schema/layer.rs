use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::project::ClipLayer;
use super::transition::Transition;

/// Polymorphic layer discriminated by the `"type"` field.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Layer {
    /// Video or image source.
    Clip(ClipLayer),
    /// Static or timed text overlay (drawtext).
    Text(TextLayer),
    /// Burned subtitles from an external ASS or SRT file.
    Subtitles(SubtitlesLayer),
    /// Audio track.
    Audio(AudioLayer),
    /// Solid color fill (background or overlay).
    Color(ColorLayer),
}

/// Static or timed text overlay.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct TextLayer {
    /// Optional identifier for referencing this layer from validation or tooling.
    pub id: Option<String>,
    /// Text to render (supports `\n` for line breaks).
    pub value: String,
    /// Start time in seconds relative to the canvas timeline.
    #[serde(rename = "in")]
    pub in_time: f64,
    /// End time in seconds (must be `> in_time`).
    pub out: f64,
    /// Typography, color, and placement.
    pub style: TextStyle,
    /// In-transition (fade/crossfade) applied at `in_time`.
    #[serde(default)]
    pub in_transition: Option<Transition>,
    /// Out-transition applied before `out`.
    #[serde(default)]
    pub out_transition: Option<Transition>,
}

/// Typography and placement for a [`TextLayer`].
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct TextStyle {
    /// Font family name (resolved via fontconfig) or path to a font file.
    pub font: String,
    /// Font size in points (relative to a 1920px-tall canvas; scaled for other heights).
    pub size: u32,
    /// Fill color as `#RRGGBB` or `#RRGGBBAA`.
    pub color: String,
    /// Optional outline stroke.
    #[serde(default)]
    pub stroke: Option<Stroke>,
    /// Horizontal alignment within the text box.
    #[serde(default = "default_align")]
    pub align: TextAlign,
    /// Vertical anchor within the canvas.
    pub position: TextPosition,
    /// Vertical offset from the anchor in canvas pixels.
    #[serde(default)]
    pub margin_y: i32,
    /// Horizontal offset from the anchor in canvas pixels.
    #[serde(default)]
    pub margin_x: i32,
    /// Line height multiplier (default 1.2 inside the renderer when unset).
    #[serde(default)]
    pub line_height: Option<f64>,
}

fn default_align() -> TextAlign {
    TextAlign::Center
}

/// Outline stroke applied to text.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Stroke {
    /// Stroke width in pixels.
    pub width: u32,
    /// Stroke color as `#RRGGBB` or `#RRGGBBAA`.
    pub color: String,
}

/// Horizontal text alignment.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    /// Left-align within the text box.
    Left,
    /// Center within the text box.
    Center,
    /// Right-align within the text box.
    Right,
}

/// Vertical anchor within the canvas.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TextPosition {
    /// Anchor to the top of the canvas (with `margin_y` offset down).
    Top,
    /// Anchor to the canvas center.
    Center,
    /// Anchor to the bottom of the canvas (with `margin_y` offset up).
    Bottom,
}

/// Burned-in subtitles from an ASS or SRT file.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct SubtitlesLayer {
    /// Optional identifier.
    pub id: Option<String>,
    /// Path to an `.ass` or `.srt` file (relative to the project directory).
    pub src: PathBuf,
    /// Start time in seconds.
    #[serde(rename = "in")]
    pub in_time: f64,
    /// End time in seconds.
    pub out: f64,
}

/// Audio track layer.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct AudioLayer {
    /// Optional identifier (used as the `sidechain` target for ducking).
    pub id: Option<String>,
    /// Path to an audio file (relative to the project directory).
    pub src: PathBuf,
    /// Start time in seconds on the canvas timeline.
    #[serde(rename = "in")]
    pub in_time: f64,
    /// End time in seconds.
    pub out: f64,
    /// Optional start trim inside the source file.
    #[serde(default)]
    pub src_in: Option<f64>,
    /// Optional end trim inside the source file.
    #[serde(default)]
    pub src_out: Option<f64>,
    /// Volume adjustment in decibels (0 = unchanged).
    #[serde(default)]
    pub volume_db: f64,
    /// Fade-in duration in seconds.
    #[serde(default)]
    pub fade_in: f64,
    /// Fade-out duration in seconds.
    #[serde(default)]
    pub fade_out: f64,
    /// Sidechain compression driven by another track (typically voice → ducks music).
    #[serde(default)]
    pub duck: Option<Duck>,
}

/// Sidechain compression parameters.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Duck {
    /// Track id whose envelope drives the sidechain.
    pub sidechain: String,
    /// Compressor threshold in dB.
    pub threshold_db: f64,
    /// Compression ratio (e.g. 4.0 = 4:1).
    pub ratio: f64,
}

/// Solid color fill used as background or overlay.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct ColorLayer {
    /// Optional identifier.
    pub id: Option<String>,
    /// Color as `#RRGGBB` or `#RRGGBBAA`.
    pub value: String,
    /// Start time in seconds.
    #[serde(rename = "in")]
    pub in_time: f64,
    /// End time in seconds.
    pub out: f64,
}
