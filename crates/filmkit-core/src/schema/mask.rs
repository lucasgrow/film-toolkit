use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Alpha mask applied to a clip or image layer.
///
/// Oval and rect masks are generated procedurally by the compiler; Png uses the
/// alpha channel of an external PNG file.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Mask {
    /// Elliptical mask centered on the layer.
    Oval {
        /// Mask width in canvas pixels.
        width: u32,
        /// Mask height in canvas pixels.
        height: u32,
        /// Edge feather radius in pixels (0 = hard edge).
        #[serde(default)]
        feather: f64,
    },
    /// Rectangular mask with optional rounded corners.
    Rect {
        /// Mask width in canvas pixels.
        width: u32,
        /// Mask height in canvas pixels.
        height: u32,
        /// Corner radius in pixels (0 = square corners).
        #[serde(default)]
        corner_radius: f64,
        /// Edge feather radius in pixels.
        #[serde(default)]
        feather: f64,
    },
    /// Custom alpha mask loaded from a PNG file.
    Png {
        /// Path to the PNG file (resolved relative to the `project.json` directory).
        src: PathBuf,
    },
}
