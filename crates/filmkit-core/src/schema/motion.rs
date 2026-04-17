use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Camera-like motion applied to a still image or clip over its visible duration.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Motion {
    /// Smooth zoom + pan ("Ken Burns effect") over the layer duration.
    KenBurns {
        /// Zoom factor at the start (1.0 = no zoom).
        zoom_from: f64,
        /// Zoom factor at the end.
        zoom_to: f64,
        /// Pan positions as `[x_start, y_start, x_end, y_end]` in canvas pixels.
        pan: [f64; 4],
    },
}
