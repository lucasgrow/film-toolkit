//! MVP acceptance test 2 — full Learn From Christ structure end-to-end.
//!
//! This test exercises oval masking, a subtitles burn-in, and audio mixing
//! with sidechain ducking. It is feature-gated on `visual` because the host
//! FFmpeg must be built with libass (Homebrew's default formula is not).
//!
//! Run with:
//!
//! ```bash
//! cargo test --features visual --test mvp_lfc
//! ```

#![cfg(feature = "visual")]

use std::path::PathBuf;
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn mvp_lfc_renders_structurally_valid_mp4() {
    let bin = env!("CARGO_BIN_EXE_filmkit");
    let project = workspace_root().join("tests/fixtures/mvp/lfc/project.json");
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("out.mp4");

    let status = Command::new(bin)
        .args(["render"])
        .arg(&project)
        .args(["--out"])
        .arg(&out)
        .status()
        .expect("spawn filmkit");
    assert!(status.success(), "filmkit render failed");

    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height",
            "-of",
            "json",
        ])
        .arg(&out)
        .output()
        .expect("ffprobe");
    let json: serde_json::Value = serde_json::from_slice(&probe.stdout).unwrap();
    let stream = &json["streams"][0];
    assert_eq!(stream["width"], 1080);
    assert_eq!(stream["height"], 1920);
}
