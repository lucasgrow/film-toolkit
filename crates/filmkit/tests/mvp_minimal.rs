//! MVP acceptance test 1 — render the minimal fixture end-to-end via the CLI.
//!
//! This is the smallest project that exercises the full pipeline:
//! `new` → `compile` → `run_render` → MP4 validated by `ffprobe`.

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

fn fixture_dir() -> PathBuf {
    workspace_root().join("tests/fixtures/mvp/minimal")
}

#[test]
fn mvp_minimal_renders_valid_mp4() {
    let bin = env!("CARGO_BIN_EXE_filmkit");
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("out.mp4");
    let project = fixture_dir().join("project.json");

    let status = Command::new(bin)
        .args(["render"])
        .arg(&project)
        .args(["--out"])
        .arg(&out)
        .status()
        .expect("spawn filmkit render");
    assert!(status.success(), "filmkit render failed");
    assert!(out.exists(), "output should exist");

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
    assert!(probe.status.success());
    let json: serde_json::Value = serde_json::from_slice(&probe.stdout).unwrap();
    let stream = &json["streams"][0];
    assert_eq!(stream["width"], 1080);
    assert_eq!(stream["height"], 1920);
}
