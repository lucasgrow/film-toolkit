//! filmkit — CapCut-level CLI video toolkit.

pub mod cli;
pub mod commands;
pub mod output;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::output::OutputMode;

fn main() -> anyhow::Result<()> {
    let args = Cli::parse();
    let _mode = OutputMode::detect(args.json, args.quiet);

    match args.command {
        Command::New(a) => commands::run_new(a),
        Command::Compile(a) => commands::run_compile(a),
        Command::Render(a) => tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .context("tokio runtime")?
            .block_on(commands::run_render(a)),
        Command::AddClip(_)
        | Command::AddText(_)
        | Command::AddAudio(_)
        | Command::AddSubtitles(_) => anyhow::bail!("add-* subcommands: implemented in task-17"),
        Command::Transcribe(_) => anyhow::bail!("filmkit transcribe: implemented in task-20"),
        Command::Kinetic(_) => anyhow::bail!("filmkit kinetic: implemented in task-22"),
        Command::Config(_) | Command::Cache(_) => anyhow::bail!("config/cache: post-MVP"),
    }
}

use anyhow::Context as _;
