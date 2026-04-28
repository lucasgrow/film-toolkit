//! Round-trip and snapshot tests for the schema.
//!
//! Round-trip ensures that deserializing then re-serializing a fixture produces
//! the same `Project` value. Snapshot tests (via `insta`) lock the canonical
//! JSON form so accidental drift is caught.

use pretty_assertions::assert_eq;

use super::*;

const MINIMAL: &str = include_str!("../../tests/fixtures/schema/minimal.json");
const ALL_LAYERS: &str = include_str!("../../tests/fixtures/schema/all-layers.json");
const LFC: &str = include_str!("../../tests/fixtures/schema/lfc-short.json");
const EDL_CANONICAL: &str = include_str!("../../tests/fixtures/schema/edl-canonical.json");

fn round_trip(json: &str) -> Project {
    let project: Project = serde_json::from_str(json).expect("parse fixture");
    let re = serde_json::to_string_pretty(&project).expect("serialize");
    let re_parsed: Project = serde_json::from_str(&re).expect("re-parse");
    assert_eq!(project, re_parsed, "round-trip mismatch");
    project
}

#[test]
fn minimal_round_trips() {
    let project = round_trip(MINIMAL);
    assert_eq!(project.name, "minimal");
    assert_eq!(project.tracks.len(), 1);
    assert_eq!(project.tracks[0].layers.len(), 1);
}

#[test]
fn all_layers_round_trips() {
    let project = round_trip(ALL_LAYERS);
    assert_eq!(project.tracks.len(), 6);
    // Sanity: every Mask variant, every Motion, every Transition, every layer type exercised.
    let has = |k: &str| {
        project
            .tracks
            .iter()
            .any(|t| t.layers.iter().any(|l| layer_kind(l) == k))
    };
    assert!(has("clip"));
    assert!(has("text"));
    assert!(has("subtitles"));
    assert!(has("audio"));
    assert!(has("color"));
}

#[test]
fn lfc_short_round_trips() {
    let project = round_trip(LFC);
    assert_eq!(project.name, "francisco-sultan");
    assert_eq!(project.canvas.duration, 37.0);
    assert_eq!(project.tracks.len(), 5);
}

#[test]
fn snapshot_minimal() {
    let project: Project = serde_json::from_str(MINIMAL).unwrap();
    insta::assert_json_snapshot!(project);
}

#[test]
fn snapshot_all_layers() {
    let project: Project = serde_json::from_str(ALL_LAYERS).unwrap();
    insta::assert_json_snapshot!(project);
}

#[test]
fn snapshot_lfc_short() {
    let project: Project = serde_json::from_str(LFC).unwrap();
    insta::assert_json_snapshot!(project);
}

fn layer_kind(layer: &Layer) -> &'static str {
    match layer {
        Layer::Clip(_) => "clip",
        Layer::Text(_) => "text",
        Layer::Subtitles(_) => "subtitles",
        Layer::Audio(_) => "audio",
        Layer::Color(_) => "color",
    }
}

#[test]
fn edl_canonical_round_trips() {
    let edl: EdlFile = serde_json::from_str(EDL_CANONICAL).expect("parse edl");
    let re = serde_json::to_string_pretty(&edl).expect("serialize");
    let re_parsed: EdlFile = serde_json::from_str(&re).expect("re-parse");
    assert_eq!(edl, re_parsed, "round-trip mismatch");
    assert_eq!(edl.schema_version, "1.0");
    assert_eq!(edl.keep_ranges.len(), 3);
    assert_eq!(edl.cut_ranges.len(), 5);

    // Sanity: the canonical fixture exercises every non-derived CutReason.
    let reasons: Vec<&CutReason> = edl.cut_ranges.iter().map(|c| &c.reason).collect();
    assert!(reasons.iter().any(|r| matches!(r, CutReason::Silence)));
    assert!(
        reasons
            .iter()
            .any(|r| matches!(r, CutReason::Filler { .. }))
    );
    assert!(
        reasons
            .iter()
            .any(|r| matches!(r, CutReason::LeadingSilence))
    );
    assert!(
        reasons
            .iter()
            .any(|r| matches!(r, CutReason::TrailingSilence))
    );
}

#[test]
fn snapshot_edl_canonical() {
    let edl: EdlFile = serde_json::from_str(EDL_CANONICAL).unwrap();
    insta::assert_json_snapshot!(edl);
}
