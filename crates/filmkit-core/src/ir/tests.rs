//! IR and template integration tests.
//!
//! These tests verify that:
//! 1. The LFC template expands cleanly with canonical slots.
//! 2. The expanded output parses as a valid `Project` and passes validation.
//! 3. The snapshot of the expanded project is stable (insta).
//!
//! Path-resolving IR is exercised by integration tests in downstream crates
//! (where real file fixtures live).

use serde_json::Value;

use crate::schema::Project;
use crate::template::expand_template;
use crate::validate::validate_project;

const LFC_TEMPLATE: &str = include_str!("../../tests/fixtures/templates/lfc-template.json");
const LFC_SLOTS: &str = include_str!("../../tests/fixtures/templates/lfc-slots.json");

#[test]
fn lfc_template_expands() {
    let template: Value = serde_json::from_str(LFC_TEMPLATE).unwrap();
    let slots: Value = serde_json::from_str(LFC_SLOTS).unwrap();
    let expanded = expand_template(&template, &slots).unwrap();
    insta::assert_json_snapshot!(expanded);
}

#[test]
fn lfc_expanded_parses_as_project() {
    let template: Value = serde_json::from_str(LFC_TEMPLATE).unwrap();
    let slots: Value = serde_json::from_str(LFC_SLOTS).unwrap();
    let expanded = expand_template(&template, &slots).unwrap();
    let project: Project =
        serde_json::from_value(expanded).expect("expanded LFC template must parse as a Project");
    assert_eq!(project.name, "francisco-sultan");
    assert_eq!(project.canvas.duration, 37.0);
    assert_eq!(project.tracks.len(), 5);
    let clip_track = &project.tracks[0];
    assert_eq!(clip_track.id, "video");
    assert_eq!(clip_track.layers.len(), 7);
}

#[test]
fn lfc_expanded_validates() {
    let template: Value = serde_json::from_str(LFC_TEMPLATE).unwrap();
    let slots: Value = serde_json::from_str(LFC_SLOTS).unwrap();
    let expanded = expand_template(&template, &slots).unwrap();
    let project: Project = serde_json::from_value(expanded).unwrap();
    validate_project(&project).expect("validation should pass");
}
