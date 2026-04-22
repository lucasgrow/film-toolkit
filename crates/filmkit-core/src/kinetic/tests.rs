use std::collections::HashMap;

use super::builder::build_ass;
use super::chunker::chunk_words;
use super::highlights::HighlightsFile;
use super::preset::load_preset;
use crate::schema::Word;

fn words(ws: &[(&str, f64, f64)]) -> Vec<Word> {
    ws.iter()
        .enumerate()
        .map(|(idx, (w, s, e))| Word {
            idx,
            word: (*w).to_string(),
            start: *s,
            end: *e,
            confidence: 0.9,
        })
        .collect()
}

#[test]
fn presets_load() {
    for name in ["lfc", "tiktok", "minimal"] {
        let p = load_preset(name).expect("preset load");
        assert_eq!(p.meta.name, name);
    }
}

#[test]
fn unknown_preset_errors() {
    let err = load_preset("zzzz").unwrap_err();
    assert_eq!(err.code(), "kinetic_preset_unknown");
}

#[test]
fn chunker_breaks_on_sentence() {
    let preset = load_preset("lfc").unwrap();
    // Durations chosen so each side of the sentence break exceeds min_chunk_duration_s (1.5s).
    let ws = words(&[
        ("Em", 0.0, 0.6),
        ("1219.", 0.6, 2.0),
        ("Um", 2.1, 2.8),
        ("frade", 2.8, 4.5),
    ]);
    let chunks = chunk_words(&ws, &preset.layout);
    assert!(chunks.len() >= 2, "sentence break expected, got {chunks:?}");
}

#[test]
fn chunker_caps_at_max_words() {
    let preset = load_preset("tiktok").unwrap();
    let ws = words(&[
        ("uno", 0.0, 0.2),
        ("dos", 0.2, 0.4),
        ("tres", 0.4, 0.6),
        ("cuatro", 0.6, 0.8),
        ("cinco", 0.8, 1.0),
        ("seis", 1.0, 1.2),
    ]);
    let chunks = chunk_words(&ws, &preset.layout);
    assert_eq!(
        chunks.len(),
        2,
        "4-word chunker should split 6 words in half"
    );
    assert_eq!(chunks[0].words.len(), 4);
    assert_eq!(chunks[1].words.len(), 2);
}

#[test]
fn builder_emits_header_and_events() {
    let preset = load_preset("lfc").unwrap();
    let ws = words(&[
        ("Em", 0.0, 0.3),
        ("1219", 0.3, 0.8),
        ("Francisco", 0.9, 1.4),
    ]);
    let highlights = HighlightsFile::default();
    let ass = build_ass(&ws, &highlights, &preset, 1080, 1920);
    assert!(ass.contains("[Script Info]"));
    assert!(ass.contains("ScriptType: v4.00+"));
    assert!(ass.contains("PlayResX: 1080"));
    assert!(ass.contains("[V4+ Styles]"));
    assert!(ass.contains("Style: Default,Playfair Display Bold"));
    assert!(ass.contains("[Events]"));
    // One Dialogue per word, 3 total.
    let dialogue_count = ass.matches("Dialogue: 0,").count();
    assert_eq!(dialogue_count, 3);
}

#[test]
fn builder_applies_highlight_color() {
    let preset = load_preset("lfc").unwrap();
    let ws = words(&[("medo", 0.0, 0.3), ("reino", 0.3, 0.6)]);
    let mut highlights = HighlightsFile::default();
    highlights
        .highlights
        .insert("yellow".to_string(), vec!["medo".to_string()]);
    let ass = build_ass(&ws, &highlights, &preset, 1080, 1920);
    // yellow = #FFD700 → ASS &H00D7FF&
    assert!(
        ass.contains("&H00D7FF&"),
        "expected yellow color in output:\n{ass}"
    );
}

#[test]
fn highlights_case_insensitive() {
    let preset = load_preset("lfc").unwrap();
    let ws = words(&[("MEDO", 0.0, 0.3)]);
    let mut highlights = HighlightsFile::default();
    highlights
        .highlights
        .insert("yellow".to_string(), vec!["medo".to_string()]);
    let ass = build_ass(&ws, &highlights, &preset, 1080, 1920);
    assert!(ass.contains("&H00D7FF&"));
}

#[test]
fn current_word_scale_applied_when_non_default() {
    let preset = load_preset("tiktok").unwrap();
    let ws = words(&[("hey", 0.0, 0.3), ("yo", 0.3, 0.6)]);
    let highlights = HighlightsFile::default();
    let ass = build_ass(&ws, &highlights, &preset, 1080, 1920);
    // tiktok preset has scale=1.2 → expect \fscx120
    assert!(ass.contains("\\fscx120"));
}

#[test]
fn highlights_file_default_schema_version() {
    let json = serde_json::json!({ "highlights": { "yellow": ["a"] } });
    let parsed: HighlightsFile = serde_json::from_value(json).unwrap();
    assert_eq!(parsed.schema_version, "1.0");
    let yellow: &Vec<String> = parsed.highlights.get("yellow").unwrap();
    assert_eq!(yellow, &vec!["a".to_string()]);
}

#[test]
fn highlights_file_full_round_trip() {
    let mut h = HighlightsFile::default();
    h.highlights
        .insert("yellow".to_string(), vec!["fogueira".to_string()]);
    h.phrases = HashMap::new();
    let json = serde_json::to_string(&h).unwrap();
    let round: HighlightsFile = serde_json::from_str(&json).unwrap();
    assert_eq!(h, round);
}
