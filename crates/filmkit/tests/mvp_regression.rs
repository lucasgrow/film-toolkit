//! Regression fixtures — every edge case the compiler must survive.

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

fn regression_dir() -> PathBuf {
    workspace_root().join("tests/fixtures/mvp/regression")
}

fn compile_project(name: &str) -> std::process::Output {
    let bin = env!("CARGO_BIN_EXE_filmkit");
    Command::new(bin)
        .args(["compile"])
        .arg(regression_dir().join(name))
        .args(["--dry-run"])
        .output()
        .expect("spawn filmkit compile")
}

#[test]
fn empty_text_still_validates() {
    let out = compile_project("empty-text.json");
    assert!(
        out.status.success(),
        "empty-text.json should validate: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn long_title_still_validates() {
    let out = compile_project("long-title.json");
    assert!(
        out.status.success(),
        "long-title.json should validate: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn multi_language_still_validates() {
    let out = compile_project("multi-language.json");
    assert!(
        out.status.success(),
        "multi-language.json should validate: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}
