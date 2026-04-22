//! `filmkit render` — compile + execute a project end-to-end.
//!
//! Templates (`--template` / `--slots`) are accepted in the CLI surface but
//! expansion is wired in task-23 once `templates/lfc-short.json` ships.

use anyhow::Context;
use filmkit_core::ir::from_project;
use filmkit_core::schema::Project;
use filmkit_ffmpeg::{compile, run_render};

use crate::cli::RenderArgs;

/// Execute `filmkit render`.
pub async fn run(args: RenderArgs) -> anyhow::Result<()> {
    let project_path = args
        .project
        .clone()
        .context("render: --template path is only wired in task-23; pass a direct project.json")?;

    let json = std::fs::read_to_string(&project_path)
        .with_context(|| format!("read {}", project_path.display()))?;
    let project: Project = serde_json::from_str(&json).context("parse project.json")?;
    let ir = from_project(project, &project_path).context("validate project")?;
    let graph = compile(&ir);

    if args.dry_run {
        let spec = filmkit_ffmpeg::emit_filter_complex(&graph);
        println!("{spec}");
        return Ok(());
    }

    if args.out.exists() && !args.force {
        anyhow::bail!(
            "output {} exists (pass --force to overwrite)",
            args.out.display()
        );
    }

    run_render(&graph, &args.out, |_ev| {})
        .await
        .context("ffmpeg execute")?;
    Ok(())
}
