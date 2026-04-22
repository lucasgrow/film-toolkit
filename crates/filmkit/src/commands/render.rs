//! `filmkit render` — compile + execute a project end-to-end.
//!
//! Supports three input modes:
//! * `--template NAME --slots FILE` — resolve a named template, expand slots,
//!   render the resulting project.
//! * `project.json` (positional) — render the file directly.
//! * `--dry-run` with either mode — emit the filter_complex and exit.

use anyhow::Context;
use filmkit_core::ir::from_project;
use filmkit_core::schema::Project;
use filmkit_core::template::{expand_template, resolve_template};
use filmkit_ffmpeg::{compile, run_render};
use serde_json::Value;

use crate::cli::RenderArgs;

/// Execute `filmkit render`.
pub async fn run(args: RenderArgs) -> anyhow::Result<()> {
    let (project, project_path) = load_project(&args)?;
    let ir = from_project(project, &project_path).context("validate project")?;
    let graph = compile(&ir);

    if args.dry_run {
        println!("{}", filmkit_ffmpeg::emit_filter_complex(&graph));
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

fn load_project(args: &RenderArgs) -> anyhow::Result<(Project, std::path::PathBuf)> {
    if let Some(template_name) = args.template.as_ref() {
        let slots_path = args
            .slots
            .as_ref()
            .context("--template requires --slots SLOTS.json")?;
        let template_src = resolve_template(template_name).context("resolve template")?;
        let template: Value = serde_json::from_str(&template_src).context("parse template JSON")?;
        let slots: Value = serde_json::from_str(
            &std::fs::read_to_string(slots_path)
                .with_context(|| format!("read {}", slots_path.display()))?,
        )
        .context("parse slots JSON")?;
        let expanded = expand_template(&template, &slots).context("expand template")?;
        let project: Project =
            serde_json::from_value(expanded).context("expanded template → project")?;
        let project_root = slots_path
            .parent()
            .map(std::path::Path::to_path_buf)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        // Treat the slots file's parent as the project root, synthesising a
        // sentinel path so `from_project` has something to canonicalise.
        let sentinel = project_root.join("__template_project.json");
        Ok((project, sentinel))
    } else {
        let path = args
            .project
            .clone()
            .context("pass either a project.json path or --template + --slots")?;
        let json =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        let project: Project = serde_json::from_str(&json).context("parse project.json")?;
        Ok((project, path))
    }
}
