//! CLI output mode (TTY progress bars vs NDJSON events).
//!
//! Expanded in task-18 into a full event sink. For now this stub just holds
//! the auto-detected mode so `main.rs` can wire it through to the executor.

use is_terminal::IsTerminal as _;

/// Output mode resolved from CLI flags + TTY detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// Interactive terminal with progress bars (indicatif).
    Tty,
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
        Self::Tty
    }
}
