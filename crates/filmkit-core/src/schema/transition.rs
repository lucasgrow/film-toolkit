use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// In/out transition between a layer and its neighbours (or canvas background).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Transition {
    /// Linear alpha fade over the given duration.
    Fade {
        /// Duration in seconds.
        duration: f64,
    },
    /// Crossfade against the underlying layer(s).
    Crossfade {
        /// Duration in seconds.
        duration: f64,
    },
}
