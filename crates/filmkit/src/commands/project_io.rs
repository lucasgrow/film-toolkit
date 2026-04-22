//! Helpers to load, mutate, and save a `project.json` atomically.

use std::path::Path;

use anyhow::Context;
use filmkit_core::schema::{Project, Track, TrackKind};

/// Load a project file.
pub fn load(path: &Path) -> anyhow::Result<Project> {
    let json = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let project = serde_json::from_str(&json).context("parse project.json")?;
    Ok(project)
}

/// Save a project file atomically (tmp write + rename).
pub fn save(path: &Path, project: &Project) -> anyhow::Result<()> {
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(project).context("serialize project")?;
    std::fs::write(&tmp, json).with_context(|| format!("write {}", tmp.display()))?;
    std::fs::rename(&tmp, path)
        .with_context(|| format!("rename {} → {}", tmp.display(), path.display()))?;
    Ok(())
}

/// Return a mutable reference to the track with the given id, creating it
/// (appended to the end of `project.tracks`) when absent.
pub fn get_or_create_track<'a>(
    project: &'a mut Project,
    id: &str,
    kind: TrackKind,
) -> &'a mut Track {
    if let Some(idx) = project.tracks.iter().position(|t| t.id == id) {
        return &mut project.tracks[idx];
    }
    project.tracks.push(Track {
        id: id.to_string(),
        kind,
        layers: Vec::new(),
    });
    project.tracks.last_mut().unwrap()
}
