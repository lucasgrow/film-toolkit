//! `filmkit edit-apply` end-to-end integration test.

use std::path::PathBuf;

const PROJECT: &str = r##"{
  "schema_version": "1.0",
  "name": "test",
  "canvas": {"width": 1080, "height": 1920, "fps": 30, "duration": 50.0, "background": "#000000"},
  "tracks": [
    {
      "id": "main",
      "type": "video",
      "layers": [
        {
          "type": "clip",
          "id": "intro",
          "src": "raw.mp4",
          "in": 0.0,
          "out": 50.0
        }
      ]
    }
  ]
}
"##;

const EDL: &str = r##"{
  "schema_version": "1.0",
  "source_path": "raw.mp4",
  "source_duration_s": 50.0,
  "keep_ranges": [
    {"start_s": 1.0, "end_s": 5.0},
    {"start_s": 10.0, "end_s": 20.0},
    {"start_s": 30.0, "end_s": 35.0}
  ],
  "cut_ranges": []
}
"##;

fn run_filmkit(args: &[&str]) -> std::process::Output {
    let bin = env!("CARGO_BIN_EXE_filmkit");
    std::process::Command::new(bin)
        .args(args)
        .output()
        .expect("spawn filmkit")
}

#[test]
fn apply_writes_three_clips_with_correct_trims() {
    let tmp = tempfile::tempdir().unwrap();
    let project_path: PathBuf = tmp.path().join("project.json");
    let edl_path: PathBuf = tmp.path().join("edl.json");
    std::fs::write(&project_path, PROJECT).unwrap();
    std::fs::write(&edl_path, EDL).unwrap();

    let out = run_filmkit(&[
        "edit-apply",
        project_path.to_str().unwrap(),
        edl_path.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "filmkit edit-apply failed: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );

    let body = std::fs::read_to_string(&project_path).unwrap();
    let project: serde_json::Value = serde_json::from_str(&body).unwrap();
    let layers = project["tracks"][0]["layers"].as_array().unwrap();
    assert_eq!(layers.len(), 3);
    assert_eq!(layers[0]["src_in"], 1.0);
    assert_eq!(layers[0]["src_out"], 5.0);
    assert_eq!(layers[0]["in"], 0.0);
    assert_eq!(layers[0]["out"], 4.0);
    assert_eq!(layers[2]["src_in"], 30.0);
    assert_eq!(layers[2]["src_out"], 35.0);
    assert_eq!(layers[2]["id"], "intro__keep-2");
}

#[test]
fn dry_run_does_not_mutate_project_file() {
    let tmp = tempfile::tempdir().unwrap();
    let project_path = tmp.path().join("project.json");
    let edl_path = tmp.path().join("edl.json");
    std::fs::write(&project_path, PROJECT).unwrap();
    std::fs::write(&edl_path, EDL).unwrap();

    let out = run_filmkit(&[
        "edit-apply",
        project_path.to_str().unwrap(),
        edl_path.to_str().unwrap(),
        "--dry-run",
    ]);
    assert!(out.status.success());
    let body = std::fs::read_to_string(&project_path).unwrap();
    // File on disk is still the original (single clip).
    let project: serde_json::Value = serde_json::from_str(&body).unwrap();
    let layers = project["tracks"][0]["layers"].as_array().unwrap();
    assert_eq!(layers.len(), 1);
    // stdout has the new project (3 clips).
    let stdout = String::from_utf8(out.stdout).unwrap();
    let printed: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(printed["tracks"][0]["layers"].as_array().unwrap().len(), 3);
}

#[test]
fn missing_clip_id_when_ambiguous_errors() {
    const TWO_CLIPS: &str = r##"{
      "schema_version": "1.0",
      "name": "test",
      "canvas": {"width": 1080, "height": 1920, "fps": 30, "duration": 50.0, "background": "#000000"},
      "tracks": [
        {
          "id": "main",
          "type": "video",
          "layers": [
            {"type": "clip", "id": "a", "src": "raw.mp4", "in": 0.0, "out": 5.0},
            {"type": "clip", "id": "b", "src": "raw.mp4", "in": 5.0, "out": 10.0}
          ]
        }
      ]
    }"##;
    let tmp = tempfile::tempdir().unwrap();
    let project_path = tmp.path().join("project.json");
    let edl_path = tmp.path().join("edl.json");
    std::fs::write(&project_path, TWO_CLIPS).unwrap();
    std::fs::write(&edl_path, EDL).unwrap();

    let out = run_filmkit(&[
        "edit-apply",
        project_path.to_str().unwrap(),
        edl_path.to_str().unwrap(),
    ]);
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("more than one"), "stderr={stderr}");
}

#[test]
fn strict_source_rejects_mismatch() {
    const MISMATCH_EDL: &str = r##"{
      "schema_version": "1.0",
      "source_path": "different.mp4",
      "source_duration_s": 50.0,
      "keep_ranges": [{"start_s": 1.0, "end_s": 5.0}],
      "cut_ranges": []
    }"##;
    let tmp = tempfile::tempdir().unwrap();
    let project_path = tmp.path().join("project.json");
    let edl_path = tmp.path().join("edl.json");
    std::fs::write(&project_path, PROJECT).unwrap();
    std::fs::write(&edl_path, MISMATCH_EDL).unwrap();

    let out = run_filmkit(&[
        "edit-apply",
        project_path.to_str().unwrap(),
        edl_path.to_str().unwrap(),
        "--strict-source",
    ]);
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("source_path"), "stderr={stderr}");
}
