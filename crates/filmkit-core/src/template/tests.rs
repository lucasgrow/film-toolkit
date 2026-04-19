use serde_json::json;

use super::expand::expand_template;

#[test]
fn scalar_substitution() {
    let template = json!({ "value": "$slot.hook" });
    let slots = json!({ "hook": "UM FRADE" });
    let expanded = expand_template(&template, &slots).unwrap();
    assert_eq!(expanded, json!({ "value": "UM FRADE" }));
}

#[test]
fn number_substitution_preserves_type() {
    let template = json!({ "duration": "$slot.duration" });
    let slots = json!({ "duration": 37.0 });
    let expanded = expand_template(&template, &slots).unwrap();
    assert_eq!(expanded, json!({ "duration": 37.0 }));
}

#[test]
fn for_each_expands_array() {
    let template = json!({
        "$for_each": "$slot.clips",
        "as": "c",
        "template": { "src": "$c.src", "in": "$c.in", "out": "$c.out" }
    });
    let slots = json!({
        "clips": [
            { "src": "a.mp4", "in": 0.0, "out": 4.0 },
            { "src": "b.mp4", "in": 4.0, "out": 9.0 }
        ]
    });
    let expanded = expand_template(&template, &slots).unwrap();
    assert_eq!(
        expanded,
        json!([
            { "src": "a.mp4", "in": 0.0, "out": 4.0 },
            { "src": "b.mp4", "in": 4.0, "out": 9.0 }
        ])
    );
}

#[test]
fn missing_slot_returns_typed_error() {
    let template = json!({ "value": "$slot.missing" });
    let slots = json!({ "present": "x" });
    let err = expand_template(&template, &slots).unwrap_err();
    assert_eq!(err.code(), "template_slot_missing");
}

#[test]
fn plain_strings_pass_through() {
    let template = json!({ "value": "literal text" });
    let slots = json!({});
    let expanded = expand_template(&template, &slots).unwrap();
    assert_eq!(expanded, json!({ "value": "literal text" }));
}

#[test]
fn for_each_rejects_non_array_source() {
    let template = json!({
        "$for_each": "$slot.not_array",
        "as": "x",
        "template": { "a": "$x" }
    });
    let slots = json!({ "not_array": "oops" });
    let err = expand_template(&template, &slots).unwrap_err();
    assert_eq!(err.code(), "schema_invalid");
}

#[test]
fn nested_for_each() {
    let template = json!({
        "tracks": [
            {
                "id": "video",
                "layers": {
                    "$for_each": "$slot.clips",
                    "as": "c",
                    "template": { "type": "clip", "src": "$c.src" }
                }
            }
        ]
    });
    let slots = json!({ "clips": [ { "src": "a.mp4" }, { "src": "b.mp4" } ] });
    let expanded = expand_template(&template, &slots).unwrap();
    assert_eq!(
        expanded,
        json!({
            "tracks": [
                {
                    "id": "video",
                    "layers": [
                        { "type": "clip", "src": "a.mp4" },
                        { "type": "clip", "src": "b.mp4" }
                    ]
                }
            ]
        })
    );
}

#[test]
fn for_each_requires_as_and_template() {
    let bad = json!({ "$for_each": "$slot.x" });
    let slots = json!({ "x": [] });
    let err = expand_template(&bad, &slots).unwrap_err();
    assert_eq!(err.code(), "schema_invalid");
}

#[test]
fn dotted_slot_path() {
    let template = json!({ "value": "$slot.metadata.author" });
    let slots = json!({ "metadata": { "author": "Lucas" } });
    let expanded = expand_template(&template, &slots).unwrap();
    assert_eq!(expanded, json!({ "value": "Lucas" }));
}

#[test]
fn arrays_in_template_recurse() {
    let template = json!([ { "x": "$slot.a" }, { "x": "$slot.b" } ]);
    let slots = json!({ "a": 1, "b": 2 });
    let expanded = expand_template(&template, &slots).unwrap();
    assert_eq!(expanded, json!([ { "x": 1 }, { "x": 2 } ]));
}
