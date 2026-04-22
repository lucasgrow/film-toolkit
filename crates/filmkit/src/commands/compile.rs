//! `filmkit compile` — print the filter graph without running ffmpeg.

use anyhow::Context;
use filmkit_core::ir::from_project;
use filmkit_core::schema::Project;
use filmkit_ffmpeg::{compile as compile_graph, emit_filter_complex};

use crate::cli::CompileArgs;

/// Execute `filmkit compile`.
pub fn run(args: CompileArgs) -> anyhow::Result<()> {
    let json = std::fs::read_to_string(&args.project)
        .with_context(|| format!("read {}", args.project.display()))?;
    let project: Project = serde_json::from_str(&json).context("parse project.json")?;
    let ir = from_project(project, &args.project).context("validate project")?;
    if args.dry_run {
        println!("OK: {} validated", args.project.display());
        return Ok(());
    }
    let graph = compile_graph(&ir);
    println!("{}", emit_filter_complex(&graph));
    Ok(())
}
