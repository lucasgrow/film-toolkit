//! `filmkit` CLI definition via `clap` derive macros.
//!
//! Every subcommand surface in Contract 8 of the PRD is declared here; actual
//! implementations live in `commands/` and are wired from `main.rs` as they
//! land in subsequent tasks.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// Top-level CLI entry point.
#[derive(Parser, Debug)]
#[command(name = "filmkit", version, about, long_about = None)]
pub struct Cli {
    /// Emit NDJSON events to stdout (auto-enabled when stdout is not a TTY).
    #[arg(long, global = true)]
    pub json: bool,
    /// Suppress progress output.
    #[arg(long, short, global = true)]
    pub quiet: bool,
    /// Increase log verbosity (-v, -vv, -vvv).
    #[arg(long, short, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,
    /// Subcommand to execute.
    #[command(subcommand)]
    pub command: Command,
}

/// All subcommands.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Create a new `project.json` with the given canvas parameters.
    New(NewArgs),
    /// Render a project to MP4 (or expand a template + slots first).
    Render(RenderArgs),
    /// Compile a project: print the FFmpeg `filter_complex` without running.
    Compile(CompileArgs),
    /// Append a clip layer to a project.
    AddClip(AddClipArgs),
    /// Append a text overlay layer.
    AddText(AddTextArgs),
    /// Append an audio layer.
    AddAudio(AddAudioArgs),
    /// Append a subtitles (ASS/SRT) layer.
    AddSubtitles(AddSubtitlesArgs),
    /// Transcribe an audio file into a `words.json`.
    Transcribe(TranscribeArgs),
    /// Build a kinetic captions ASS file from a words.json + highlights.json.
    Kinetic(KineticArgs),
    /// Compute an EDL by detecting filler words and silence gaps in a words.json.
    Edit(EditArgs),
    /// Apply an EDL onto a project.json: replace one ClipLayer with N keep-range clips.
    EditApply(EditApplyArgs),
    /// Read or write persisted configuration.
    Config(ConfigArgs),
    /// Manage the render cache.
    Cache(CacheArgs),
    /// Granular captions workflow (init / apply / render).
    Captions {
        /// Captions sub-operation.
        #[command(subcommand)]
        op: CaptionsOp,
    },
}

/// Captions sub-operations.
#[derive(Subcommand, Debug)]
pub enum CaptionsOp {
    /// Convert a `words.json` into an editable `captions.json`.
    Init {
        /// Path to a `words.json` produced by `filmkit transcribe`.
        words: PathBuf,
        /// Preset name (e.g. `lfc`, `tiktok`, `minimal`).
        #[arg(long, default_value = "lfc")]
        style: String,
        /// Custom preset file (overrides `--style`).
        #[arg(long)]
        style_file: Option<PathBuf>,
        /// Canvas width.
        #[arg(long, default_value_t = 1080)]
        width: u32,
        /// Canvas height.
        #[arg(long, default_value_t = 1920)]
        height: u32,
        /// Output `captions.json`.
        #[arg(long)]
        out: PathBuf,
    },
    /// Merge a `highlights.json` or Markdown script into an existing
    /// `captions.json` so keywords pick up the per-word style overrides.
    ApplyHighlights {
        /// Path to the captions script to mutate.
        captions: PathBuf,
        /// Highlights file (or omit and use `--from-markdown`).
        highlights: Option<PathBuf>,
        /// Extract highlights from a Markdown script's `**bold**` tokens.
        #[arg(long, conflicts_with = "highlights")]
        from_markdown: Option<PathBuf>,
    },
    /// Render a `captions.json` into an ASS subtitles file.
    Render {
        /// Captions script.
        captions: PathBuf,
        /// Output path.
        #[arg(long)]
        out: PathBuf,
    },
}

/// Arguments to `filmkit new`.
#[derive(Args, Debug)]
pub struct NewArgs {
    /// Path of the new project file.
    pub path: PathBuf,
    /// Canvas size `WxH`.
    #[arg(long, default_value = "1080x1920")]
    pub size: String,
    /// Frames per second.
    #[arg(long, default_value_t = 30)]
    pub fps: u32,
    /// Total duration in seconds.
    #[arg(long, default_value_t = 10.0)]
    pub duration: f64,
    /// Background color.
    #[arg(long, default_value = "#000000")]
    pub bg: String,
    /// Project name (defaults to the file stem).
    #[arg(long)]
    pub name: Option<String>,
}

/// Arguments to `filmkit render`.
#[derive(Args, Debug)]
pub struct RenderArgs {
    /// Direct path to a `project.json` (conflicts with `--template`).
    pub project: Option<PathBuf>,
    /// Template name to resolve (conflicts with `project`).
    #[arg(long, conflicts_with = "project")]
    pub template: Option<String>,
    /// Slots JSON for the template (required when `--template` is used).
    #[arg(long, requires = "template")]
    pub slots: Option<PathBuf>,
    /// Output MP4 path.
    #[arg(long)]
    pub out: PathBuf,
    /// Print the filter graph and exit without rendering.
    #[arg(long)]
    pub dry_run: bool,
    /// Overwrite `--out` if it already exists.
    #[arg(long)]
    pub force: bool,
}

/// Arguments to `filmkit compile`.
#[derive(Args, Debug)]
pub struct CompileArgs {
    /// Project to compile.
    pub project: PathBuf,
    /// Validate only; do not print the filter_complex string.
    #[arg(long)]
    pub dry_run: bool,
}

/// Arguments to `filmkit add-clip`.
#[derive(Args, Debug)]
pub struct AddClipArgs {
    /// Project JSON to mutate.
    pub project: PathBuf,
    /// Source media (relative to the project directory).
    pub src: PathBuf,
    /// Optional layer id.
    #[arg(long)]
    pub id: Option<String>,
    /// Target track id (created if absent).
    #[arg(long, default_value = "main")]
    pub track: String,
    /// Layer start time (seconds). Defaults to the end of the target track.
    #[arg(long = "in", value_name = "SECS")]
    pub in_time: Option<f64>,
    /// Layer end time (seconds). Required.
    #[arg(long)]
    pub out: f64,
    /// Optional `src_in` trim inside the source.
    #[arg(long)]
    pub src_in: Option<f64>,
    /// Optional `src_out` trim inside the source.
    #[arg(long)]
    pub src_out: Option<f64>,
    /// Optional mask shape: `oval:WxH` | `rect:WxH` | `png:path`.
    #[arg(long)]
    pub mask: Option<String>,
    /// Enable default Ken Burns motion (zoom 1.0→1.12).
    #[arg(long)]
    pub ken_burns: bool,
    /// X offset inside canvas (pixels).
    #[arg(long)]
    pub x: Option<f64>,
    /// Y offset inside canvas (pixels).
    #[arg(long)]
    pub y: Option<f64>,
}

/// Arguments to `filmkit add-text`.
#[derive(Args, Debug)]
pub struct AddTextArgs {
    /// Project JSON to mutate.
    pub project: PathBuf,
    /// Text content (supports `\n` for line breaks).
    #[arg(long)]
    pub value: String,
    /// Layer id.
    #[arg(long)]
    pub id: Option<String>,
    /// Target track id.
    #[arg(long, default_value = "overlay")]
    pub track: String,
    /// Persistent across the entire canvas duration (overrides `--in`/`--out`).
    #[arg(long)]
    pub persistent: bool,
    /// Start time (seconds).
    #[arg(long = "in", value_name = "SECS", conflicts_with = "persistent")]
    pub in_time: Option<f64>,
    /// End time (seconds).
    #[arg(long, conflicts_with = "persistent")]
    pub out: Option<f64>,
    /// Font family name or file path.
    #[arg(long, default_value = "Playfair Display Bold")]
    pub font: String,
    /// Font size in pixels.
    #[arg(long, default_value_t = 52)]
    pub size: u32,
    /// Fill color.
    #[arg(long, default_value = "#FFFFFF")]
    pub color: String,
    /// Anchor position on the canvas: `top` | `center` | `bottom`.
    #[arg(long, default_value = "top")]
    pub position: String,
}

/// Arguments to `filmkit add-audio`.
#[derive(Args, Debug)]
pub struct AddAudioArgs {
    /// Project JSON to mutate.
    pub project: PathBuf,
    /// Audio source path.
    pub src: PathBuf,
    /// Optional layer id (used as duck sidechain target).
    #[arg(long)]
    pub id: Option<String>,
    /// Target track id.
    #[arg(long, default_value = "voice")]
    pub track: String,
    /// Layer start time (seconds).
    #[arg(long = "in", value_name = "SECS", default_value_t = 0.0)]
    pub in_time: f64,
    /// Layer end time (seconds).
    #[arg(long)]
    pub out: f64,
    /// Volume adjustment in dB.
    #[arg(long, default_value_t = 0.0)]
    pub volume_db: f64,
    /// Enable sidechain ducking driven by another track.
    #[arg(long)]
    pub duck: bool,
    /// Sidechain source track id (defaults to `voice`).
    #[arg(long, requires = "duck")]
    pub duck_sidechain: Option<String>,
}

/// Arguments to `filmkit add-subtitles`.
#[derive(Args, Debug)]
pub struct AddSubtitlesArgs {
    /// Project JSON to mutate.
    pub project: PathBuf,
    /// Path to an ASS or SRT file.
    pub src: PathBuf,
    /// Optional layer id.
    #[arg(long)]
    pub id: Option<String>,
    /// Target track id.
    #[arg(long, default_value = "captions")]
    pub track: String,
}

/// Arguments to `filmkit transcribe`.
#[derive(Args, Debug)]
pub struct TranscribeArgs {
    /// Audio file to transcribe.
    pub audio: PathBuf,
    /// Output path for the generated `words.json`.
    #[arg(long)]
    pub out: PathBuf,
    /// Hint the language (ISO 639-1 code, e.g. `pt`).
    #[arg(long)]
    pub language: Option<String>,
    /// Override the Whisper model.
    #[arg(long, default_value = "whisper-large-v3-turbo")]
    pub model: String,
}

/// Arguments to `filmkit kinetic`.
#[derive(Args, Debug)]
pub struct KineticArgs {
    /// `words.json` produced by `filmkit transcribe`.
    pub words: Option<PathBuf>,
    /// `highlights.json` listing words/phrases to color.
    pub highlights: Option<PathBuf>,
    /// Built-in preset name.
    #[arg(long, default_value = "lfc")]
    pub style: String,
    /// Custom preset file (overrides `--style`).
    #[arg(long)]
    pub style_file: Option<PathBuf>,
    /// Read Markdown emphasis (`**word**`) from the given script to seed highlights.
    #[arg(long, conflicts_with = "highlights")]
    pub from_markdown: Option<PathBuf>,
    /// Accompanying audio file when using `--from-markdown`.
    #[arg(long, requires = "from_markdown")]
    pub audio: Option<PathBuf>,
    /// Output ASS file.
    #[arg(long)]
    pub out: PathBuf,
}

/// Arguments to `filmkit edit`.
#[derive(Args, Debug)]
pub struct EditArgs {
    /// `words.json` produced by `filmkit transcribe`.
    pub words: PathBuf,
    /// Output `edl.json` path.
    #[arg(long)]
    pub out: PathBuf,
    /// Inter-word gap above this duration (seconds) is cut as silence.
    #[arg(long, default_value_t = 0.4)]
    pub silence_threshold: f64,
    /// Keep ranges shorter than this (seconds) are dropped.
    #[arg(long, default_value_t = 0.3)]
    pub min_keep: f64,
    /// Padding (seconds) shrunk off each side of every keep range.
    #[arg(long, default_value_t = 0.05)]
    pub min_gap: f64,
    /// Override the built-in filler list (one word per line).
    #[arg(long)]
    pub fillers_file: Option<PathBuf>,
    /// Include the aggressive filler tier (`like`, `tipo`, `né`, etc.).
    #[arg(long)]
    pub aggressive: bool,
    /// Override the language detected in `words.json`.
    #[arg(long)]
    pub language: Option<String>,
    /// Print a one-line summary of cuts and time saved after writing the EDL.
    #[arg(long)]
    pub report: bool,
}

/// Arguments to `filmkit edit-apply`.
#[derive(Args, Debug)]
pub struct EditApplyArgs {
    /// `project.json` to mutate.
    pub project: PathBuf,
    /// `edl.json` produced by `filmkit edit`.
    pub edl: PathBuf,
    /// Identify the target clip by id (required if more than one exists).
    #[arg(long)]
    pub clip_id: Option<String>,
    /// Restrict the search to a specific track id.
    #[arg(long)]
    pub track: Option<String>,
    /// Promote a `source_path` mismatch from a warning to a hard error.
    #[arg(long)]
    pub strict_source: bool,
    /// Print the resulting JSON to stdout instead of writing back to `project`.
    #[arg(long)]
    pub dry_run: bool,
}

/// Arguments to `filmkit config`.
#[derive(Args, Debug)]
pub struct ConfigArgs {
    /// Config operation.
    #[command(subcommand)]
    pub op: ConfigOp,
}

/// Config sub-operations.
#[derive(Subcommand, Debug)]
pub enum ConfigOp {
    /// Print a configured value.
    Get {
        /// Dotted key name (e.g. `groq.api_key`).
        key: String,
    },
    /// Persist a configured value.
    Set {
        /// Dotted key.
        key: String,
        /// Value.
        value: String,
    },
    /// List every configured value (sensitive values redacted).
    List,
}

/// Arguments to `filmkit cache`.
#[derive(Args, Debug)]
pub struct CacheArgs {
    /// Cache operation.
    #[command(subcommand)]
    pub op: CacheOp,
}

/// Cache sub-operations.
#[derive(Subcommand, Debug)]
pub enum CacheOp {
    /// List cache entries.
    List,
    /// Delete cache entries (optionally older than N days).
    Clean {
        /// Only remove entries older than this many days.
        #[arg(long)]
        older_than: Option<u32>,
    },
    /// Print the cache directory path.
    Path,
}
