//! `filmkit edit` end-to-end integration test.
//!
//! Writes a synthetic `words.json` to a tempdir, invokes the binary, then
//! parses the resulting `edl.json` and asserts the algorithm's invariants
//! survived the CLI round-trip.

use std::path::PathBuf;

const SYNTHETIC_WORDS: &str = r#"{
  "schema_version": "1.0",
  "language": "en",
  "audio_path": "raw.mp4",
  "audio_duration_s": 6.0,
  "model": "whisper-large-v3-turbo",
  "words": [
    {"idx": 0, "word": "hello",   "start": 1.0, "end": 1.5, "confidence": 0.9},
    {"idx": 1, "word": "this",    "start": 1.6, "end": 1.9, "confidence": 0.9},
    {"idx": 2, "word": "is",      "start": 1.95, "end": 2.1, "confidence": 0.9},
    {"idx": 3, "word": "uh",      "start": 2.2, "end": 2.4, "confidence": 0.4},
    {"idx": 4, "word": "filmkit", "start": 2.6, "end": 3.4, "confidence": 0.9},
    {"idx": 5, "word": "edit",    "start": 3.5, "end": 4.0, "confidence": 0.9}
  ],
  "segments": [
    {"idx": 0, "text": "hello this is uh filmkit edit", "start": 1.0, "end": 4.0, "word_range": [0, 6]}
  ]
}
"#;

fn run_filmkit(args: &[&str]) -> std::process::Output {
    let bin = env!("CARGO_BIN_EXE_filmkit");
    std::process::Command::new(bin)
        .args(args)
        .output()
        .expect("spawn filmkit")
}

#[test]
fn edit_round_trip_produces_valid_edl() {
    let tmp = tempfile::tempdir().unwrap();
    let words_path: PathBuf = tmp.path().join("words.json");
    let edl_path: PathBuf = tmp.path().join("edl.json");
    std::fs::write(&words_path, SYNTHETIC_WORDS).unwrap();

    let out = run_filmkit(&[
        "edit",
        words_path.to_str().unwrap(),
        "--out",
        edl_path.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "filmkit edit failed: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );

    let body = std::fs::read_to_string(&edl_path).unwrap();
    let edl: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(edl["schema_version"], "1.0");
    assert_eq!(edl["source_path"], "raw.mp4");
    let keeps = edl["keep_ranges"].as_array().unwrap();
    assert!(!keeps.is_empty(), "keep_ranges must not be empty");

    let cuts = edl["cut_ranges"].as_array().unwrap();
    let has_filler = cuts.iter().any(|c| c["reason"]["type"] == "filler");
    assert!(has_filler, "fixture has 'uh' — must produce a filler cut");
    let has_leading = cuts
        .iter()
        .any(|c| c["reason"]["type"] == "leading_silence");
    assert!(has_leading, "fixture has 1.0s leading silence");
    let has_trailing = cuts
        .iter()
        .any(|c| c["reason"]["type"] == "trailing_silence");
    assert!(has_trailing, "fixture has 2.0s trailing silence");
}

#[test]
fn edit_report_prints_summary_to_stdout() {
    let tmp = tempfile::tempdir().unwrap();
    let words_path = tmp.path().join("words.json");
    let edl_path = tmp.path().join("edl.json");
    std::fs::write(&words_path, SYNTHETIC_WORDS).unwrap();

    let out = run_filmkit(&[
        "edit",
        words_path.to_str().unwrap(),
        "--out",
        edl_path.to_str().unwrap(),
        "--report",
    ]);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("kept") && stdout.contains("removed"),
        "report missing summary: {stdout:?}"
    );
}

#[test]
fn edit_aggressive_pt_cuts_speech_crutches() {
    const PT_WORDS: &str = r#"{
      "schema_version": "1.0",
      "language": "pt",
      "audio_path": "raw.mp4",
      "audio_duration_s": 3.0,
      "model": "whisper-large-v3-turbo",
      "words": [
        {"idx": 0, "word": "olá",    "start": 0.0, "end": 0.5, "confidence": 0.9},
        {"idx": 1, "word": "tipo",   "start": 0.55, "end": 0.95, "confidence": 0.9},
        {"idx": 2, "word": "mundo",  "start": 1.0, "end": 1.8, "confidence": 0.9}
      ],
      "segments": [
        {"idx": 0, "text": "olá tipo mundo", "start": 0.0, "end": 1.8, "word_range": [0, 3]}
      ]
    }
    "#;
    let tmp = tempfile::tempdir().unwrap();
    let words_path = tmp.path().join("words.json");
    let edl_path = tmp.path().join("edl.json");
    std::fs::write(&words_path, PT_WORDS).unwrap();

    let out = run_filmkit(&[
        "edit",
        words_path.to_str().unwrap(),
        "--out",
        edl_path.to_str().unwrap(),
        "--aggressive",
    ]);
    assert!(
        out.status.success(),
        "filmkit edit --aggressive failed: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let body = std::fs::read_to_string(&edl_path).unwrap();
    let edl: serde_json::Value = serde_json::from_str(&body).unwrap();
    let cuts = edl["cut_ranges"].as_array().unwrap();
    let tipo_cut = cuts
        .iter()
        .any(|c| c["reason"]["type"] == "filler" && c["reason"]["word"] == "tipo");
    assert!(tipo_cut, "tipo must be cut with --aggressive in PT");
}

#[test]
fn edit_rejects_unsupported_schema_version() {
    let bad = r#"{
      "schema_version": "2.0",
      "language": "en",
      "audio_path": "raw.mp4",
      "audio_duration_s": 1.0,
      "model": "x",
      "words": [],
      "segments": []
    }"#;
    let tmp = tempfile::tempdir().unwrap();
    let words_path = tmp.path().join("words.json");
    let edl_path = tmp.path().join("edl.json");
    std::fs::write(&words_path, bad).unwrap();

    let out = run_filmkit(&[
        "edit",
        words_path.to_str().unwrap(),
        "--out",
        edl_path.to_str().unwrap(),
    ]);
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("schema_version"));
}
