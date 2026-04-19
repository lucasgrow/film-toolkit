//! Typed errors for `filmkit-core`.
//!
//! Every variant maps to a stable `code()` string (Contract 6 in the PRD).
//! Downstream crates match on [`Error::code`] for programmatic retry logic
//! and structured error events.

use std::path::PathBuf;

use thiserror::Error;

/// The canonical error type for `filmkit-core`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// Generic schema validation failure with a free-form message.
    #[error("schema invalid: {0}")]
    SchemaInvalid(String),

    /// `schema_version` is not supported by this runtime.
    #[error("schema_version {found} is unsupported (supported: {supported})")]
    SchemaVersionUnsupported {
        /// The version string from the `project.json` document.
        found: String,
        /// The version string supported by this runtime.
        supported: String,
    },

    /// A layer references an asset that was not found on disk.
    #[error("missing asset: {path} (referenced by {referenced_by})")]
    MissingAsset {
        /// The resolved (absolute) asset path.
        path: PathBuf,
        /// Layer identifier (id or synthesized `track[idx]`).
        referenced_by: String,
    },

    /// A layer path resolves outside the allowed project root.
    #[error("asset {path} resolves outside project root {project_root}")]
    AssetOutsideProject {
        /// The resolved (absolute) asset path.
        path: PathBuf,
        /// The project root (directory containing `project.json`).
        project_root: PathBuf,
    },

    /// A layer extends past the canvas duration.
    #[error(
        "layer {layer_id} on track {track_id}: out={out} exceeds canvas duration {canvas_duration}"
    )]
    DurationOverflow {
        /// Layer identifier.
        layer_id: String,
        /// Track identifier.
        track_id: String,
        /// Declared `out` time.
        out: f64,
        /// Canvas duration.
        canvas_duration: f64,
    },

    /// `out` must be strictly greater than `in`.
    #[error("layer {layer_id}: out ({out}) must be > in ({in_time})")]
    DurationInvalid {
        /// Layer identifier.
        layer_id: String,
        /// Declared `in` time.
        in_time: f64,
        /// Declared `out` time.
        out: f64,
    },

    /// A declared track contains no layers.
    #[error("track {track_id} has no layers")]
    TrackEmpty {
        /// Track identifier.
        track_id: String,
    },

    /// Requested kinetic preset does not exist.
    #[error("kinetic preset '{name}' not found")]
    KineticPresetUnknown {
        /// Preset name passed on the command line.
        name: String,
    },

    /// Template references a `$slot.X` that was not provided.
    #[error("template slot '{slot}' not provided")]
    TemplateSlotMissing {
        /// Slot name (without the `$slot.` prefix).
        slot: String,
    },

    /// A `project.json` or `words.json` failed low-level parsing.
    #[error("json parse error: {0}")]
    JsonParse(#[from] serde_json::Error),

    /// I/O failure reading a fixture, template, or asset.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl Error {
    /// Returns the stable error code (matches PRD Contract 6).
    ///
    /// Agents match on this string to decide retry/abort behaviour.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Error::SchemaInvalid(_) => "schema_invalid",
            Error::SchemaVersionUnsupported { .. } => "schema_version_unsupported",
            Error::MissingAsset { .. } => "missing_asset",
            Error::AssetOutsideProject { .. } => "asset_outside_project",
            Error::DurationOverflow { .. } => "duration_overflow",
            Error::DurationInvalid { .. } => "duration_invalid",
            Error::TrackEmpty { .. } => "track_empty",
            Error::KineticPresetUnknown { .. } => "kinetic_preset_unknown",
            Error::TemplateSlotMissing { .. } => "template_slot_missing",
            Error::JsonParse(_) => "schema_invalid",
            Error::Io(_) => "io_error",
        }
    }
}

/// Convenience alias for `Result<T, Error>` used throughout `filmkit-core`.
pub type Result<T> = std::result::Result<T, Error>;
