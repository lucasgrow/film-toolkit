//! Error mapping from `filmkit-core` into `miette` diagnostics + stable exit
//! codes.
//!
//! `main.rs` catches any `anyhow::Error`, calls [`exit_code_for`] to classify
//! it, and exits with the matching code.

use anyhow::Error;

/// Map an [`anyhow::Error`] chain to a stable exit code (Contract 7 of the PRD).
pub fn exit_code_for(err: &Error) -> i32 {
    let code = filmkit_code(err);
    match code {
        // Schema / validation errors.
        Some(
            "schema_invalid"
            | "schema_version_unsupported"
            | "duration_overflow"
            | "duration_invalid"
            | "track_empty"
            | "kinetic_preset_unknown"
            | "template_slot_missing"
            | "output_exists",
        ) => 2,
        // I/O errors (missing assets, permissions, path traversal).
        Some("missing_asset" | "asset_outside_project" | "io_error" | "output_forbidden") => 3,
        // FFmpeg execution errors.
        Some(
            "ffmpeg_not_found"
            | "ffmpeg_version_too_old"
            | "ffmpeg_encode_failed"
            | "ffmpeg_filter_invalid",
        ) => 4,
        // External API errors.
        Some("groq_auth_failed" | "groq_rate_limit" | "groq_server_error" | "groq_timeout") => 5,
        _ => 1,
    }
}

/// Walk the error chain looking for a [`filmkit_core::errors::Error`] and
/// return its [`code()`] string.
fn filmkit_code(err: &Error) -> Option<&'static str> {
    for cause in err.chain() {
        if let Some(c) = cause.downcast_ref::<filmkit_core::errors::Error>() {
            return Some(c.code());
        }
    }
    None
}

/// Suggested hint for an error code (optional; surfaced in TTY output).
#[must_use]
pub fn hint_for(code: &str) -> Option<&'static str> {
    match code {
        "missing_asset" => Some("check the path and that the file exists"),
        "ffmpeg_not_found" => Some("install ffmpeg: brew install ffmpeg / apt install ffmpeg"),
        "ffmpeg_version_too_old" => Some("filmkit requires FFmpeg ≥ 6.0"),
        "groq_auth_failed" => {
            Some("set GROQ_API_KEY or run: filmkit config set groq.api_key <key>")
        }
        _ => None,
    }
}
