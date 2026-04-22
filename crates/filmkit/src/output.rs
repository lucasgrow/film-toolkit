//! CLI output: TTY progress bars vs NDJSON events.
//!
//! [`OutputMode::detect`] picks one of the three modes based on flags + TTY
//! detection. [`OutputMode::emit`] dispatches a single [`Event`] to the right
//! backend. `filmkit-ffmpeg` calls `emit` through the callback passed to
//! `run_render`.

use std::io::Write;
use std::sync::Mutex;

use filmkit_ffmpeg::Event;
use indicatif::{ProgressBar, ProgressStyle};
use is_terminal::IsTerminal as _;

/// Output backend for CLI events.
pub enum OutputMode {
    /// Interactive terminal with a live progress bar.
    Tty(Mutex<ProgressBar>),
    /// Emit NDJSON events to stdout.
    Json,
    /// Suppress everything.
    Quiet,
}

impl OutputMode {
    /// Resolve an [`OutputMode`] from the parsed CLI flags.
    pub fn detect(json_flag: bool, quiet: bool) -> Self {
        if quiet {
            return Self::Quiet;
        }
        if json_flag || !std::io::stdout().is_terminal() {
            return Self::Json;
        }
        let bar = ProgressBar::new(100);
        bar.set_style(
            ProgressStyle::with_template("{msg:<12} [{bar:30.cyan/blue}] {percent:>3}% {spinner}")
                .unwrap()
                .progress_chars("=>-"),
        );
        bar.set_message("rendering");
        Self::Tty(Mutex::new(bar))
    }

    /// Emit a single [`Event`].
    pub fn emit(&self, event: Event) {
        match self {
            Self::Quiet => {}
            Self::Json => emit_ndjson(&event),
            Self::Tty(bar) => emit_tty(bar, &event),
        }
    }

    /// Finalise any open progress indicators.
    pub fn finish(&self) {
        if let Self::Tty(bar) = self {
            if let Ok(b) = bar.lock() {
                b.finish_and_clear();
            }
        }
    }
}

fn emit_ndjson(event: &Event) {
    let json = serde_json::to_string(event).unwrap_or_else(|_| "{}".to_string());
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{json}");
    let _ = stdout.flush();
}

fn emit_tty(bar: &Mutex<ProgressBar>, event: &Event) {
    let Ok(bar) = bar.lock() else { return };
    match event {
        Event::Ffmpeg { pct, fps, .. } => {
            bar.set_position((*pct).into());
            if let Some(f) = fps {
                bar.set_message(format!("{f} fps"));
            }
        }
        Event::Done { output, .. } => {
            bar.finish_with_message(format!("done → {}", output.display()));
        }
        Event::Start { op, .. } => {
            bar.set_message(op.clone());
        }
        Event::Compile { stage, pct, .. } => {
            bar.set_message(format!("compile/{stage}"));
            bar.set_position((*pct).into());
        }
    }
}
