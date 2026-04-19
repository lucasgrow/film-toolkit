//! Validation tests: every error code has at least one regression test.

use super::project::{SUPPORTED_SCHEMA_VERSION, validate_project};
use crate::schema::{Canvas, ColorLayer, Layer, Project, Track, TrackKind};

fn base_project() -> Project {
    Project {
        schema_version: SUPPORTED_SCHEMA_VERSION.to_string(),
        name: "test".to_string(),
        canvas: Canvas {
            width: 1080,
            height: 1920,
            fps: 30,
            duration: 5.0,
            background: "#000000".to_string(),
        },
        tracks: vec![Track {
            id: "main".to_string(),
            kind: TrackKind::Video,
            layers: vec![Layer::Color(ColorLayer {
                id: None,
                value: "#FFFFFF".to_string(),
                in_time: 0.0,
                out: 5.0,
            })],
        }],
        assets: Default::default(),
        metadata: Default::default(),
    }
}

#[test]
fn base_project_passes() {
    validate_project(&base_project()).expect("base fixture should validate");
}

#[test]
fn unsupported_schema_version_rejected() {
    let mut p = base_project();
    p.schema_version = "2.0".to_string();
    let err = validate_project(&p).unwrap_err();
    assert_eq!(err.code(), "schema_version_unsupported");
}

#[test]
fn zero_duration_rejected() {
    let mut p = base_project();
    p.canvas.duration = 0.0;
    let err = validate_project(&p).unwrap_err();
    assert_eq!(err.code(), "schema_invalid");
}

#[test]
fn empty_track_rejected() {
    let mut p = base_project();
    p.tracks[0].layers.clear();
    let err = validate_project(&p).unwrap_err();
    assert_eq!(err.code(), "track_empty");
}

#[test]
fn duration_invalid_when_out_lte_in() {
    let mut p = base_project();
    p.tracks[0].layers[0] = Layer::Color(ColorLayer {
        id: None,
        value: "#FFF".to_string(),
        in_time: 3.0,
        out: 3.0,
    });
    let err = validate_project(&p).unwrap_err();
    assert_eq!(err.code(), "duration_invalid");
}

#[test]
fn duration_overflow_detected() {
    let mut p = base_project();
    p.tracks[0].layers[0] = Layer::Color(ColorLayer {
        id: None,
        value: "#FFF".to_string(),
        in_time: 0.0,
        out: 10.0,
    });
    let err = validate_project(&p).unwrap_err();
    assert_eq!(err.code(), "duration_overflow");
}

#[test]
fn minimal_fixture_validates() {
    let json = include_str!("../../tests/fixtures/schema/minimal.json");
    let p: Project = serde_json::from_str(json).unwrap();
    validate_project(&p).expect("minimal fixture should validate");
}

#[test]
fn lfc_fixture_validates() {
    let json = include_str!("../../tests/fixtures/schema/lfc-short.json");
    let p: Project = serde_json::from_str(json).unwrap();
    validate_project(&p).expect("lfc fixture should validate");
}
