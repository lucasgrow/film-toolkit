//! `filmkit new` — scaffold a new `project.json`.

use anyhow::Context;
use filmkit_core::schema::{Assets, Canvas, Metadata, Project};

use crate::cli::NewArgs;

/// Execute `filmkit new`.
pub fn run(args: NewArgs) -> anyhow::Result<()> {
    let (width, height) = parse_size(&args.size)?;
    let name = args
        .name
        .or_else(|| {
            args.path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "untitled".to_string());

    let project = Project {
        schema_version: "1.0".to_string(),
        name,
        canvas: Canvas {
            width,
            height,
            fps: args.fps,
            duration: args.duration,
            background: args.bg,
        },
        tracks: Vec::new(),
        assets: Assets::default(),
        metadata: Metadata::default(),
    };

    let json = serde_json::to_string_pretty(&project).context("serialize project")?;
    if let Some(parent) = args.path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("create directory {}", parent.display()))?;
        }
    }
    std::fs::write(&args.path, json).with_context(|| format!("write {}", args.path.display()))?;
    Ok(())
}

/// Parse a `WxH` size string into `(width, height)`.
fn parse_size(s: &str) -> anyhow::Result<(u32, u32)> {
    let (w, h) = s
        .split_once('x')
        .with_context(|| format!("invalid --size '{s}' (expected WxH, e.g. 1080x1920)"))?;
    let width: u32 = w.parse().context("invalid width")?;
    let height: u32 = h.parse().context("invalid height")?;
    Ok((width, height))
}
