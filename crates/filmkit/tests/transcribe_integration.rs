//! `filmkit transcribe` integration test.
//!
//! Requires `GROQ_API_KEY` to exercise the real API; skipped otherwise so CI
//! without the secret still passes.

use std::path::PathBuf;

fn fixtures_dir() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests/fixtures")
}

#[test]
#[ignore = "requires GROQ_API_KEY"]
fn transcribe_audio_produces_valid_words_json() {
    if std::env::var("GROQ_API_KEY").is_err() {
        eprintln!("skipping: GROQ_API_KEY not set");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("words.json");
    let bin = env!("CARGO_BIN_EXE_filmkit");
    let status = std::process::Command::new(bin)
        .args(["transcribe"])
        .arg(fixtures_dir().join("audio-1s-music.wav"))
        .args(["--out"])
        .arg(&out)
        .status()
        .expect("spawn filmkit");
    assert!(status.success());
    let body = std::fs::read_to_string(&out).unwrap();
    assert!(body.contains("\"schema_version\": \"1.0\""));
    assert!(body.contains("\"words\""));
}
