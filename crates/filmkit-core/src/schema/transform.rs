use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 2D affine transform applied to a layer before compositing.
///
/// All fields default to identity (`x=0`, `y=0`, `scale=1.0`, `opacity=1.0`, `rotation=0`).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Transform {
    /// Horizontal offset from canvas center, in canvas pixels.
    #[serde(default)]
    pub x: f64,
    /// Vertical offset from canvas center, in canvas pixels (positive = down).
    #[serde(default)]
    pub y: f64,
    /// Uniform scale factor applied to the layer (1.0 = original size).
    #[serde(default = "one")]
    pub scale: f64,
    /// Layer opacity, clamped to `[0.0, 1.0]`.
    #[serde(default = "one")]
    pub opacity: f64,
    /// Rotation in degrees, clockwise.
    #[serde(default)]
    pub rotation: f64,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            opacity: 1.0,
            rotation: 0.0,
        }
    }
}

fn one() -> f64 {
    1.0
}
