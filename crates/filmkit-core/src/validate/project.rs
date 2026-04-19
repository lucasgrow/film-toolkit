//! Schema-only validation (no filesystem access).

use crate::errors::{Error, Result};
use crate::schema::{Layer, Project};

/// The only `schema_version` string accepted by this runtime.
pub const SUPPORTED_SCHEMA_VERSION: &str = "1.0";

/// Validates structural invariants of a parsed project.
///
/// Checks:
/// - `schema_version` matches [`SUPPORTED_SCHEMA_VERSION`]
/// - `canvas.duration > 0`
/// - every track has at least one layer
/// - every layer has `out > in` and `out <= canvas.duration`
pub fn validate_project(project: &Project) -> Result<()> {
    if project.schema_version != SUPPORTED_SCHEMA_VERSION {
        return Err(Error::SchemaVersionUnsupported {
            found: project.schema_version.clone(),
            supported: SUPPORTED_SCHEMA_VERSION.to_string(),
        });
    }
    if project.canvas.duration <= 0.0 {
        return Err(Error::SchemaInvalid(
            "canvas.duration must be > 0".to_string(),
        ));
    }
    for track in &project.tracks {
        if track.layers.is_empty() {
            return Err(Error::TrackEmpty {
                track_id: track.id.clone(),
            });
        }
        for (idx, layer) in track.layers.iter().enumerate() {
            let (in_time, out) = layer_times(layer);
            let id = layer_id(layer, idx, &track.id);
            if out <= in_time {
                return Err(Error::DurationInvalid {
                    layer_id: id,
                    in_time,
                    out,
                });
            }
            if out > project.canvas.duration {
                return Err(Error::DurationOverflow {
                    layer_id: id,
                    track_id: track.id.clone(),
                    out,
                    canvas_duration: project.canvas.duration,
                });
            }
        }
    }
    Ok(())
}

fn layer_times(layer: &Layer) -> (f64, f64) {
    match layer {
        Layer::Clip(l) => (l.in_time, l.out),
        Layer::Text(l) => (l.in_time, l.out),
        Layer::Subtitles(l) => (l.in_time, l.out),
        Layer::Audio(l) => (l.in_time, l.out),
        Layer::Color(l) => (l.in_time, l.out),
    }
}

fn layer_id(layer: &Layer, idx: usize, track_id: &str) -> String {
    let explicit = match layer {
        Layer::Clip(l) => l.id.clone(),
        Layer::Text(l) => l.id.clone(),
        Layer::Subtitles(l) => l.id.clone(),
        Layer::Audio(l) => l.id.clone(),
        Layer::Color(l) => l.id.clone(),
    };
    explicit.unwrap_or_else(|| format!("{track_id}[{idx}]"))
}
