//! Preset loading.

use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;

use crate::errors::{Error, Result};

const LFC: &str = include_str!("presets/lfc.toml");
const TIKTOK: &str = include_str!("presets/tiktok.toml");
const MINIMAL: &str = include_str!("presets/minimal.toml");

/// Full kinetic preset loaded from TOML.
#[derive(Debug, Clone, Deserialize)]
pub struct KineticPreset {
    /// Preset metadata.
    pub meta: Meta,
    /// Layout / chunking rules.
    pub layout: Layout,
    /// Caption anchor position on the canvas.
    pub position: Position,
    /// Typography settings.
    pub typography: Typography,
    /// Default per-word style.
    pub default_style: WordStyle,
    /// Current-word styling overrides.
    pub current_word: CurrentWord,
    /// Named color palette used by `highlights.json`.
    pub colors: HashMap<String, String>,
}

/// Human-friendly preset description.
#[derive(Debug, Clone, Deserialize)]
pub struct Meta {
    /// Preset identifier (e.g. `lfc`).
    pub name: String,
    /// Short description for `filmkit --help` output.
    pub description: String,
}

/// Chunking rules.
#[derive(Debug, Clone, Deserialize)]
pub struct Layout {
    /// Hard cap on words per visible caption line.
    pub max_words_per_line: usize,
    /// Hard cap on characters per visible caption line.
    pub max_chars_per_line: usize,
    /// Minimum chunk duration (seconds).
    pub min_chunk_duration_s: f64,
    /// Maximum chunk duration (seconds).
    pub max_chunk_duration_s: f64,
    /// Whether sentence boundaries split chunks.
    pub break_on_sentence: bool,
}

/// Caption anchor on the canvas.
#[derive(Debug, Clone, Deserialize)]
pub struct Position {
    /// `top`, `center`, or `bottom`.
    pub anchor: String,
    /// Extra vertical margin from the anchor, as a percentage of canvas height.
    pub margin_v_pct: u32,
    /// Horizontal alignment (`left`, `center`, `right`).
    pub align: String,
}

/// Typography.
#[derive(Debug, Clone, Deserialize)]
pub struct Typography {
    /// Font family name or path.
    pub font: String,
    /// Base font size in pixels.
    pub size: u32,
    /// Line height multiplier.
    pub line_height: f64,
}

/// Default per-word style (applied when no highlight overrides).
#[derive(Debug, Clone, Deserialize)]
pub struct WordStyle {
    /// Fill color `#RRGGBB`.
    pub color: String,
    /// Stroke (border) width in pixels.
    pub stroke_width: u32,
    /// Stroke (border) color `#RRGGBB`.
    pub stroke_color: String,
    /// Drop-shadow depth in pixels (0 disables shadow).
    pub shadow_strength: f64,
    /// Drop-shadow color `#RRGGBB` (defaults to black when absent).
    #[serde(default)]
    pub shadow_color: Option<String>,
    /// Edge blur radius (`\be`). 0 = no blur.
    #[serde(default)]
    pub blur: Option<u32>,
}

/// Styling applied to the word currently being spoken.
#[derive(Debug, Clone, Deserialize)]
pub struct CurrentWord {
    /// Scale multiplier (e.g. 1.2 = 120%).
    pub scale: f64,
    /// Fill color when the current word is not a highlight.
    pub color: String,
    /// Underline the current word (`\u1`).
    #[serde(default)]
    pub underline: bool,
    /// Bold the current word even when the preset font is regular weight (`\b1`).
    #[serde(default)]
    pub bold: bool,
}

/// Load a built-in preset by name.
pub fn load_preset(name: &str) -> Result<KineticPreset> {
    let src = match name {
        "lfc" => LFC,
        "tiktok" => TIKTOK,
        "minimal" => MINIMAL,
        _ => {
            return Err(Error::KineticPresetUnknown {
                name: name.to_string(),
            });
        }
    };
    parse(src).map_err(|e| Error::SchemaInvalid(format!("preset `{name}` is malformed: {e}")))
}

/// Load a preset from an external TOML file.
pub fn load_preset_file(path: &Path) -> Result<KineticPreset> {
    let src = std::fs::read_to_string(path)?;
    parse(&src)
        .map_err(|e| Error::SchemaInvalid(format!("preset {} is malformed: {e}", path.display())))
}

fn parse(src: &str) -> std::result::Result<KineticPreset, toml::de::Error> {
    toml::from_str(src)
}
