//! `captions.json` — the editable intermediate between `words.json` and the
//! final ASS file.
//!
//! This is the hand-editable (or UI-editable) representation of kinetic
//! captions: chunks, per-chunk display modes, per-word style overrides,
//! animations. `filmkit captions init` produces it; `filmkit captions render`
//! consumes it.

use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A full captions document.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct CaptionsScript {
    /// Must equal `"1.0"`.
    pub schema_version: String,
    /// Canvas dimensions these captions were authored against.
    pub canvas: Canvas,
    /// Preset name used to seed defaults. Kept for reference/regeneration.
    #[serde(default)]
    pub preset: Option<String>,
    /// Style defaults inherited by every chunk unless overridden.
    pub defaults: Defaults,
    /// Ordered list of chunks.
    pub chunks: Vec<Chunk>,
}

/// Canvas reference.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Canvas {
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
}

/// Project-wide caption defaults.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Defaults {
    /// Default display mode for chunks that don't override it.
    pub display: DisplayMode,
    /// Default caption anchor.
    pub position: Position,
    /// Default font family or file path.
    pub font: String,
    /// Default font size in pixels.
    pub size: u32,
    /// Default fill color (`#RRGGBB`).
    pub color: String,
    /// Optional outline stroke.
    pub stroke: Option<Stroke>,
    /// Optional drop shadow.
    pub shadow: Option<Shadow>,
    /// Edge blur radius (0 disables).
    #[serde(default)]
    pub blur: Option<u32>,
}

/// Caption display mode.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    /// Every word of the chunk is visible for the full chunk duration; the
    /// currently-spoken word picks up the active styling (current LFC look).
    FullChunk,
    /// Every word visible; the active word gets a colour transition and
    /// optional scale bump as it is spoken.
    Karaoke,
    /// Only the currently-spoken word is visible. Replaces the previous word
    /// as the narration advances.
    WordByWord,
}

/// Caption anchor.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Position {
    /// Vertical anchor: `top` / `center` / `bottom`.
    pub anchor: String,
    /// Vertical offset from the anchor, in canvas pixels.
    #[serde(default)]
    pub y_offset: i32,
    /// Horizontal offset from the canvas centre, in canvas pixels.
    #[serde(default)]
    pub x_offset: i32,
}

/// Outline stroke.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Stroke {
    /// Stroke width in pixels.
    pub width: u32,
    /// Stroke color.
    pub color: String,
}

/// Drop shadow.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Shadow {
    /// Shadow depth in pixels (0 = no shadow).
    pub depth: f64,
    /// Shadow color.
    pub color: String,
    /// Optional shadow blur radius.
    #[serde(default)]
    pub blur: Option<u32>,
}

/// A single caption chunk.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Chunk {
    /// Stable identifier (used by an eventual editor UI).
    pub id: String,
    /// Chunk start time in seconds.
    pub start: f64,
    /// Chunk end time in seconds.
    pub end: f64,
    /// Display mode override for this chunk.
    #[serde(default)]
    pub display: Option<DisplayMode>,
    /// Position override.
    #[serde(default)]
    pub position: Option<Position>,
    /// Broad style override (font/size/color). Any field present here
    /// replaces the matching one in [`Defaults`] for this chunk only.
    #[serde(default)]
    pub style_override: Option<StyleOverride>,
    /// Words in the chunk with optional per-word overrides.
    pub words: Vec<ScriptWord>,
}

/// Partial style overrides (any field may be absent).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
pub struct StyleOverride {
    /// Font override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Size override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u32>,
    /// Fill color override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Stroke override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<Stroke>,
    /// Shadow override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<Shadow>,
}

/// A word inside a chunk.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct ScriptWord {
    /// Word text (trimmed).
    pub word: String,
    /// Word start time (seconds).
    pub start: f64,
    /// Word end time (seconds).
    pub end: f64,
    /// Optional per-word style override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<WordStyle>,
}

/// Per-word style override. Fields mirror the author controls.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
pub struct WordStyle {
    /// Fill color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Font override for this word (useful for keyword emphasis fonts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Font size override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u32>,
    /// Scale multiplier applied while the word is active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,
    /// Bold weight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    /// Italic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub italic: Option<bool>,
    /// Underline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub underline: Option<bool>,
    /// Stroke color override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_color: Option<String>,
    /// Stroke width override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<u32>,
    /// Background box colour (with alpha, e.g. `#000000CC`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg_color: Option<String>,
    /// Entry animation for the word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
}

/// Entry animation.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Animation {
    /// No animation (word appears instantly).
    None,
    /// Scale bump: 0.9 → 1.2 → 1.0 over ~200ms.
    Pop,
    /// Alpha fade-in over ~150ms.
    Fade,
    /// Slide up from 30px below final position.
    Slide,
}

impl Default for DisplayMode {
    fn default() -> Self {
        Self::Karaoke
    }
}

impl Default for Animation {
    fn default() -> Self {
        Self::None
    }
}

/// Marker module to keep the `HashMap` import used elsewhere; empty here for
/// now but reserved for future multi-colour palette lookups on the script.
#[allow(dead_code)]
mod _reserved {
    use super::*;
    pub(crate) type ColorPalette = HashMap<String, String>;
}
