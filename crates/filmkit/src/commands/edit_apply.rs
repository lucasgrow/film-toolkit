//! `filmkit edit-apply` — splice an EDL into a project.json (PRD task-31).

use anyhow::{Context, bail};
use filmkit_core::edit::{ApplyOptions, apply_edl};
use filmkit_core::schema::{EdlFile, Project};

use crate::cli::EditApplyArgs;

/// Execute `filmkit edit-apply`.
pub fn run(args: EditApplyArgs) -> anyhow::Result<()> {
    let project_raw = std::fs::read_to_string(&args.project)
        .with_context(|| format!("read {}", args.project.display()))?;
    let project: Project = serde_json::from_str(&project_raw).context("parse project.json")?;
    if project.schema_version != "1.0" {
        bail!(
            "project.json schema_version {:?} unsupported (expected \"1.0\")",
            project.schema_version
        );
    }

    let edl_raw = std::fs::read_to_string(&args.edl)
        .with_context(|| format!("read {}", args.edl.display()))?;
    let edl: EdlFile = serde_json::from_str(&edl_raw).context("parse edl.json")?;
    if edl.schema_version != "1.0" {
        bail!(
            "edl.json schema_version {:?} unsupported (expected \"1.0\")",
            edl.schema_version
        );
    }

    let opts = ApplyOptions {
        track: args.track,
        clip_id: args.clip_id,
        strict_source: args.strict_source,
    };
    let outcome = apply_edl(&project, &edl, &opts).context("apply edl onto project")?;
    for w in &outcome.warnings {
        eprintln!("warn: {w}");
    }

    let json = serde_json::to_string_pretty(&outcome.project).context("serialize project")?;
    if args.dry_run {
        println!("{json}");
    } else {
        std::fs::write(&args.project, json)
            .with_context(|| format!("write {}", args.project.display()))?;
    }

    eprintln!(
        "edit-apply: track={} clips={} canvas.duration={:.2}",
        outcome.track_id, outcome.clip_count, outcome.project.canvas.duration
    );
    Ok(())
}
