//! filmkit — CapCut-level CLI video toolkit.

pub mod cli;
pub mod output;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::output::OutputMode;

fn main() -> anyhow::Result<()> {
    let args = Cli::parse();
    let _mode = OutputMode::detect(args.json, args.quiet);

    // Subcommand dispatch. Real implementations land in tasks 16-22.
    match args.command {
        Command::New(_) => anyhow::bail!("filmkit new: implemented in task-16"),
        Command::Render(_) => anyhow::bail!("filmkit render: implemented in task-16"),
        Command::Compile(_) => anyhow::bail!("filmkit compile: implemented in task-16"),
        Command::AddClip(_)
        | Command::AddText(_)
        | Command::AddAudio(_)
        | Command::AddSubtitles(_) => anyhow::bail!("add-* subcommands: implemented in task-17"),
        Command::Transcribe(_) => anyhow::bail!("filmkit transcribe: implemented in task-20"),
        Command::Kinetic(_) => anyhow::bail!("filmkit kinetic: implemented in task-22"),
        Command::Config(_) | Command::Cache(_) => {
            anyhow::bail!("config/cache: post-MVP")
        }
    }
}
