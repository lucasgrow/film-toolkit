//! FFmpeg subprocess runner.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use thiserror::Error;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use super::events::{Event, RenderResult};
use super::progress::parse_line;
use crate::compile::emit_filter_complex;
use crate::graph::RenderGraph;

/// Errors that can occur while running ffmpeg.
#[derive(Debug, Error)]
pub enum Error {
    /// `ffmpeg` binary not found on PATH.
    #[error("ffmpeg binary not found on PATH (set FILMKIT_FFMPEG to override)")]
    FfmpegNotFound,
    /// FFmpeg version below the 6.0 minimum.
    #[error("ffmpeg version too old: {found} (minimum 6.0)")]
    VersionTooOld {
        /// Version string reported by `ffmpeg -version`.
        found: String,
    },
    /// FFmpeg subprocess returned non-zero exit.
    #[error("ffmpeg encode failed (exit={exit_code:?}): {stderr_tail}")]
    EncodeFailed {
        /// Process exit code.
        exit_code: Option<i32>,
        /// Captured stderr tail.
        stderr_tail: String,
    },
    /// I/O failure spawning or communicating with the subprocess.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Convenience alias.
pub type Result<T> = std::result::Result<T, Error>;

/// Resolve the ffmpeg binary path.
///
/// Resolution order:
///
/// 1. `FILMKIT_FFMPEG` environment variable (explicit override).
/// 2. `ffmpeg` on `PATH` (fallback).
#[must_use]
pub fn ffmpeg_binary() -> PathBuf {
    std::env::var("FILMKIT_FFMPEG")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("ffmpeg"))
}

/// Run an ffmpeg encode against the given render graph.
///
/// `on_event` receives structured [`Event`]s as the render progresses. For
/// terminal output, pipe these into an NDJSON encoder; for TTY display, into
/// an `indicatif` bar.
pub async fn run_render<F>(graph: &RenderGraph, output: &Path, on_event: F) -> Result<RenderResult>
where
    F: FnMut(Event),
{
    let filter_complex = emit_filter_complex(graph);
    let bin = ffmpeg_binary();
    let mut cmd = Command::new(&bin);
    cmd.env_remove("GROQ_API_KEY")
        .arg("-y")
        .arg("-nostdin")
        .arg("-hide_banner");

    for input in &graph.inputs {
        if let Some(start) = input.src_in {
            cmd.args(["-ss", &start.to_string()]);
        }
        if let Some(end) = input.src_out {
            cmd.args(["-to", &end.to_string()]);
        }
        cmd.args([
            "-i",
            input.path.to_str().ok_or_else(|| {
                Error::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "non-utf8 input path",
                ))
            })?,
        ]);
    }

    cmd.args(["-filter_complex", &filter_complex]);
    cmd.args(["-map", &map_label(&graph.output_video)]);
    cmd.args(["-map", &map_label(&graph.output_audio)]);
    // Pin output duration to whatever the compiler baked into the color source
    // for the base canvas; this stops `amix=duration=longest` from stretching
    // the MP4 to match a long music track.
    if let Some(duration) = base_canvas_duration(graph) {
        cmd.args(["-t", &format!("{duration}")]);
    }
    cmd.args([
        "-c:v", "libx264", "-crf", "18", "-preset", "medium", "-pix_fmt", "yuv420p",
    ]);
    cmd.args(["-c:a", "aac", "-b:a", "192k"]);
    cmd.args(["-movflags", "+faststart"]);
    cmd.arg(output);

    cmd.stdout(Stdio::null()).stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(Error::FfmpegNotFound),
        Err(e) => return Err(e.into()),
    };

    let stderr = child.stderr.take().expect("stderr piped");
    let reader = BufReader::new(stderr).lines();
    let mut on_event = on_event;
    let mut reader = reader;
    let mut stderr_tail = String::new();

    while let Some(line) = reader.next_line().await? {
        if let Some(tick) = parse_line(&line) {
            let pct = tick.time_s.map_or(0, |t| {
                if let Some(input) = graph.inputs.first() {
                    let dur = input.src_out.unwrap_or(0.0).max(1.0);
                    ((t / dur) * 100.0).clamp(0.0, 100.0) as u32
                } else {
                    0
                }
            });
            on_event(Event::Ffmpeg {
                v: 1,
                stage: "encode".to_string(),
                pct,
                fps: tick.fps,
                eta_s: None,
            });
        } else {
            stderr_tail.push_str(&line);
            stderr_tail.push('\n');
            if stderr_tail.len() > 4096 {
                let split = stderr_tail.len() - 4096;
                stderr_tail.drain(..split);
            }
        }
    }

    let status = child.wait().await?;
    if !status.success() {
        return Err(Error::EncodeFailed {
            exit_code: status.code(),
            stderr_tail,
        });
    }

    let size_bytes = std::fs::metadata(output).map(|m| m.len()).unwrap_or(0);
    Ok(RenderResult {
        output: output.to_path_buf(),
        size_bytes,
    })
}

/// The duration baked into the graph's base canvas color source, if any.
fn base_canvas_duration(graph: &RenderGraph) -> Option<f64> {
    graph.nodes.iter().find_map(|n| match &n.op {
        crate::graph::Op::ColorSrc { duration, .. } if n.id == "base_canvas" => Some(*duration),
        _ => None,
    })
}

/// `[label]` for filter outputs, `N:v`/`N:a` bare for raw streams.
fn map_label(label: &str) -> String {
    let looks_raw = label.split_once(':').is_some_and(|(n, kind)| {
        n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() && (kind == "v" || kind == "a")
    });
    if looks_raw {
        label.to_string()
    } else {
        format!("[{label}]")
    }
}
