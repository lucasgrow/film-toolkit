//! L3 integration tests: compile + execute with a real ffmpeg subprocess.
//!
//! These tests construct a `FlatProject` in code (bypassing filesystem path
//! resolution, which is exercised separately by `filmkit-core` tests), run it
//! through the compiler and executor, and validate the resulting MP4 via
//! `ffprobe`.

use std::path::PathBuf;
use std::process::Command;

use filmkit_core::ir::{FlatLayer, FlatProject, FlatTrack};
use filmkit_core::schema::{AudioLayer, Canvas, ColorLayer, Layer, TrackKind};
use filmkit_ffmpeg::{compile, run_render};
use tempfile::tempdir;

fn fixtures_dir() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests/fixtures")
}

fn canvas(duration: f64) -> Canvas {
    Canvas {
        width: 1080,
        height: 1920,
        fps: 30,
        duration,
        background: "#000000".to_string(),
    }
}

fn color_only_ir(project_root: PathBuf) -> FlatProject {
    FlatProject {
        canvas: canvas(1.0),
        project_root: project_root.clone(),
        tracks: vec![
            FlatTrack {
                id: "main".to_string(),
                kind: TrackKind::Video,
                z_index: 0,
                layers: vec![FlatLayer {
                    id: "fill".to_string(),
                    layer: Layer::Color(ColorLayer {
                        id: Some("fill".into()),
                        value: "#FFFFFF".into(),
                        in_time: 0.0,
                        out: 1.0,
                    }),
                }],
            },
            FlatTrack {
                id: "voice".to_string(),
                kind: TrackKind::Audio,
                z_index: 1,
                layers: vec![FlatLayer {
                    id: "audio".to_string(),
                    layer: Layer::Audio(AudioLayer {
                        id: Some("audio".into()),
                        src: fixtures_dir().join("audio-1s.wav"),
                        in_time: 0.0,
                        out: 1.0,
                        src_in: None,
                        src_out: None,
                        volume_db: 0.0,
                        fade_in: 0.0,
                        fade_out: 0.0,
                        duck: None,
                    }),
                }],
            },
        ],
    }
}

fn ffprobe_json(path: &std::path::Path) -> serde_json::Value {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,duration",
            "-of",
            "json",
        ])
        .arg(path)
        .output()
        .expect("ffprobe");
    assert!(
        output.status.success(),
        "ffprobe failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("ffprobe json")
}

#[tokio::test]
async fn render_color_canvas_produces_valid_mp4() {
    if Command::new("ffmpeg")
        .arg("-version")
        .output()
        .is_err_and(|_| true)
    {
        eprintln!("skipping: ffmpeg not available");
        return;
    }

    let tmp = tempdir().unwrap();
    let ir = color_only_ir(tmp.path().to_path_buf());
    let graph = compile(&ir);
    let out_path = tmp.path().join("out.mp4");

    run_render(&graph, &out_path, |_ev| {})
        .await
        .expect("render");

    assert!(out_path.exists(), "output file must exist");
    let probe = ffprobe_json(&out_path);
    let stream = &probe["streams"][0];
    assert_eq!(stream["width"], 1080, "width mismatch");
    assert_eq!(stream["height"], 1920, "height mismatch");
}
