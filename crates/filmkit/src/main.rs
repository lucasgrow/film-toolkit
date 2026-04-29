//! filmkit — CapCut-level CLI video toolkit.

pub mod cli;
pub mod commands;
pub mod errors;
pub mod output;

use anyhow::Context as _;
use clap::Parser;

use crate::cli::{Cli, Command};
use crate::output::OutputMode;

fn main() {
    let exit_code = match run() {
        Ok(()) => 0,
        Err(err) => {
            let code = errors::exit_code_for(&err);
            eprintln!("error: {err:#}");
            code
        }
    };
    std::process::exit(exit_code);
}

fn run() -> anyhow::Result<()> {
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
        Command::AddClip(a) => commands::run_add_clip(a),
        Command::AddText(a) => commands::run_add_text(a),
        Command::AddAudio(a) => commands::run_add_audio(a),
        Command::AddSubtitles(a) => commands::run_add_subtitles(a),
        Command::Transcribe(a) => tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .context("tokio runtime")?
            .block_on(commands::run_transcribe(a)),
        Command::Kinetic(a) => tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .context("tokio runtime")?
            .block_on(commands::run_kinetic(a)),
        Command::Edit(a) => commands::run_edit(a),
        Command::EditApply(a) => commands::run_edit_apply(a),
        Command::Config(_) | Command::Cache(_) => anyhow::bail!("config/cache: post-MVP"),
        Command::Captions { op } => commands::run_captions(op),
    }
}
