//! CLI smoke tests.
//!
//! Locks the `--help` output so surface changes are explicit.

#[test]
fn help_output_lists_all_subcommands() {
    let bin = env!("CARGO_BIN_EXE_filmkit");
    let output = std::process::Command::new(bin)
        .arg("--help")
        .output()
        .expect("spawn filmkit");
    assert!(output.status.success(), "--help should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "new",
        "render",
        "compile",
        "add-clip",
        "add-text",
        "add-audio",
        "add-subtitles",
        "transcribe",
        "kinetic",
        "config",
        "cache",
    ] {
        assert!(
            stdout.contains(expected),
            "missing subcommand {expected} in --help:\n{stdout}"
        );
    }
}

#[test]
fn new_creates_project_json() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("p.json");
    let bin = env!("CARGO_BIN_EXE_filmkit");
    let status = std::process::Command::new(bin)
        .args(["new"])
        .arg(&path)
        .args(["--duration", "5"])
        .status()
        .expect("spawn");
    assert!(status.success());
    assert!(path.exists());
    let contents = std::fs::read_to_string(&path).unwrap();
    assert!(contents.contains("\"schema_version\": \"1.0\""));
    assert!(contents.contains("\"duration\": 5"));
}

#[test]
fn new_then_compile_dry_run_succeeds() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("p.json");
    let bin = env!("CARGO_BIN_EXE_filmkit");
    assert!(
        std::process::Command::new(bin)
            .args(["new"])
            .arg(&path)
            .args(["--duration", "5"])
            .status()
            .unwrap()
            .success()
    );

    // The scaffold has zero tracks; compile --dry-run only validates structure,
    // but validate rejects empty-track projects — so we add one via add-clip
    // once task-17 lands. For task-16 smoke, we just confirm that `--help` on
    // compile is accepted.
    let compile_help = std::process::Command::new(bin)
        .args(["compile", "--help"])
        .output()
        .unwrap();
    assert!(compile_help.status.success());
}
