//! Path validation and resolution.
//!
//! Every layer that references an external file has its `src` field resolved
//! to an absolute path via:
//!
//! 1. If absolute, use as-is.
//! 2. Else, join with the canonicalized project root.
//! 3. Canonicalize (follows symlinks; must exist → `MissingAsset`).
//! 4. Check that the canonical path starts with the project root OR is
//!    explicitly within the user's home directory.

use std::path::{Path, PathBuf};

use crate::errors::{Error, Result};
use crate::schema::{Layer, Project};

/// A [`Project`] paired with its validated absolute project root.
///
/// Emitted by [`validate_and_resolve_paths`] once every referenced asset has
/// been checked. Downstream phases (IR, compiler) rely on `project_root` for
/// further relative-path resolution.
#[derive(Debug, Clone)]
pub struct ResolvedProject {
    /// The validated project (unchanged).
    pub project: Project,
    /// Canonical absolute directory containing the source `project.json` file.
    pub project_root: PathBuf,
}

/// Validates and resolves every file reference in the project.
///
/// Returns a [`ResolvedProject`] on success.
///
/// # Arguments
///
/// * `project` — a validated [`Project`] (schema checks already passed).
/// * `project_path` — filesystem path of the `project.json` file itself
///   (its parent directory becomes the project root).
pub fn validate_and_resolve_paths(
    project: Project,
    project_path: &Path,
) -> Result<ResolvedProject> {
    // Accept both relative and absolute project paths. Relative paths are
    // resolved against the current working directory so `filmkit render
    // short.json` works without the caller needing to prefix `./`.
    let absolute = if project_path.is_absolute() {
        project_path.to_path_buf()
    } else {
        std::env::current_dir()?.join(project_path)
    };
    let project_root = absolute
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| Error::SchemaInvalid("project.json must have a parent dir".to_string()))?
        .canonicalize()?;

    for (track_idx, track) in project.tracks.iter().enumerate() {
        for (layer_idx, layer) in track.layers.iter().enumerate() {
            let ref_id = layer_ref_id(layer, layer_idx, &track.id);
            for src in layer_srcs(layer) {
                resolve_and_check(src, &project_root, &ref_id, track_idx, layer_idx)?;
            }
        }
    }

    Ok(ResolvedProject {
        project,
        project_root,
    })
}

fn resolve_and_check(
    src: &Path,
    project_root: &Path,
    ref_id: &str,
    _track_idx: usize,
    _layer_idx: usize,
) -> Result<()> {
    let expanded = expand_tilde(src);
    let joined = if expanded.is_absolute() {
        expanded
    } else {
        project_root.join(&expanded)
    };
    let canonical = joined.canonicalize().map_err(|_| Error::MissingAsset {
        path: joined.clone(),
        referenced_by: ref_id.to_string(),
    })?;

    let home = dirs::home_dir();
    let inside_project = canonical.starts_with(project_root);
    let inside_home = home.as_ref().is_some_and(|h| canonical.starts_with(h));
    if !inside_project && !inside_home {
        return Err(Error::AssetOutsideProject {
            path: canonical,
            project_root: project_root.to_path_buf(),
        });
    }
    Ok(())
}

fn expand_tilde(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    path.to_path_buf()
}

fn layer_ref_id(layer: &Layer, idx: usize, track_id: &str) -> String {
    let explicit = match layer {
        Layer::Clip(l) => l.id.clone(),
        Layer::Text(l) => l.id.clone(),
        Layer::Subtitles(l) => l.id.clone(),
        Layer::Audio(l) => l.id.clone(),
        Layer::Color(l) => l.id.clone(),
    };
    explicit.unwrap_or_else(|| format!("{track_id}[{idx}]"))
}

fn layer_srcs(layer: &Layer) -> Vec<&Path> {
    use crate::schema::Mask;
    let mut out: Vec<&Path> = Vec::new();
    match layer {
        Layer::Clip(l) => {
            out.push(&l.src);
            if let Some(Mask::Png { src }) = &l.mask {
                out.push(src);
            }
        }
        Layer::Subtitles(l) => out.push(&l.src),
        Layer::Audio(l) => out.push(&l.src),
        Layer::Text(_) | Layer::Color(_) => {}
    }
    out
}
