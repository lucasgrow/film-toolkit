use std::path::PathBuf;

use crate::errors::Result;
use crate::schema::{Canvas, Layer, Project, Track, TrackKind};
use crate::validate::{ResolvedProject, validate_and_resolve_paths, validate_project};

/// Validated, path-resolved project ready for compilation.
#[derive(Debug, Clone)]
pub struct FlatProject {
    /// Output canvas parameters (copied from [`Project::canvas`]).
    pub canvas: Canvas,
    /// Flattened tracks with synthesized layer ids.
    pub tracks: Vec<FlatTrack>,
    /// Canonical project root (directory containing `project.json`).
    pub project_root: PathBuf,
}

/// A track in the flat IR.
#[derive(Debug, Clone)]
pub struct FlatTrack {
    /// Unique track identifier.
    pub id: String,
    /// Track kind (video or audio).
    pub kind: TrackKind,
    /// Position of this track in the source project (0 = bottom-most).
    pub z_index: usize,
    /// Layers within the track, in their source order.
    pub layers: Vec<FlatLayer>,
}

/// A layer in the flat IR.
///
/// Wraps the original [`Layer`] but guarantees a non-optional, stable `id`
/// (synthesized as `<track_id>[<idx>]` when the schema did not provide one).
#[derive(Debug, Clone)]
pub struct FlatLayer {
    /// Stable identifier used by compiler stream labels and error messages.
    pub id: String,
    /// Original layer variant (schema data preserved as-is).
    pub layer: Layer,
}

/// Transforms a validated project into a [`FlatProject`].
///
/// This runs the two validation passes (schema + paths) and synthesizes
/// missing layer identifiers so the downstream compiler can reference every
/// layer by a stable string.
pub fn from_project(project: Project, project_path: &std::path::Path) -> Result<FlatProject> {
    validate_project(&project)?;
    let ResolvedProject {
        project,
        project_root,
    } = validate_and_resolve_paths(project, project_path)?;
    Ok(flatten(project, project_root))
}

fn flatten(project: Project, project_root: PathBuf) -> FlatProject {
    let tracks = project
        .tracks
        .into_iter()
        .enumerate()
        .map(|(z, t)| flatten_track(t, z))
        .collect();
    FlatProject {
        canvas: project.canvas,
        tracks,
        project_root,
    }
}

fn flatten_track(track: Track, z_index: usize) -> FlatTrack {
    let layers = track
        .layers
        .into_iter()
        .enumerate()
        .map(|(idx, layer)| FlatLayer {
            id: layer_id(&layer, idx, &track.id),
            layer,
        })
        .collect();
    FlatTrack {
        id: track.id,
        kind: track.kind,
        z_index,
        layers,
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
    // Underscore separator avoids the `[` / `]` characters that FFmpeg uses
    // for stream labels in filter_complex.
    explicit.unwrap_or_else(|| format!("{track_id}_{idx}"))
}
