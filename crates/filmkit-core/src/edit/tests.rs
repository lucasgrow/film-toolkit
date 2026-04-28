//! End-to-end tests for [`compute_edl`].
//!
//! Pure-function tests: build a [`WordsFile`] in memory, run the algorithm,
//! assert the resulting `keep_ranges` and `cut_ranges`. One snapshot test
//! locks the canonical output for a 20-word fixture covering every branch.

use std::path::PathBuf;

use crate::schema::{CutReason, Segment, Word, WordsFile};

use super::EditOptions;
use super::compute_edl;
use super::fillers::FillerSet;

fn word(idx: usize, w: &str, start: f64, end: f64) -> Word {
    Word {
        idx,
        word: w.to_string(),
        start,
        end,
        confidence: 0.9,
    }
}

fn make_words(audio_duration_s: f64, words: Vec<Word>) -> WordsFile {
    WordsFile {
        schema_version: "1.0".into(),
        language: "en".into(),
        audio_path: PathBuf::from("raw.mp4"),
        audio_duration_s,
        model: "whisper-large-v3-turbo".into(),
        segments: vec![Segment {
            idx: 0,
            text: words
                .iter()
                .map(|w| w.word.clone())
                .collect::<Vec<_>>()
                .join(" "),
            start: words.first().map(|w| w.start).unwrap_or(0.0),
            end: words.last().map(|w| w.end).unwrap_or(0.0),
            word_range: [0, words.len()],
        }],
        words,
    }
}

fn opts_default() -> EditOptions {
    EditOptions::default()
}

#[test]
fn empty_words_produces_empty_keep_with_full_trailing_cut() {
    let wf = make_words(5.0, vec![]);
    let edl = compute_edl(&wf, &opts_default());
    assert!(edl.keep_ranges.is_empty());
    assert_eq!(edl.cut_ranges.len(), 1);
    assert!(matches!(
        edl.cut_ranges[0].reason,
        CutReason::TrailingSilence
    ));
}

#[test]
fn single_clean_word_kept_with_padding() {
    let wf = make_words(2.0, vec![word(0, "hello", 0.5, 1.5)]);
    let edl = compute_edl(&wf, &opts_default());
    assert_eq!(edl.keep_ranges.len(), 1);
    let kr = &edl.keep_ranges[0];
    // 0.5 + 0.025, 1.5 - 0.025
    assert!((kr.start_s - 0.525).abs() < 1e-9);
    assert!((kr.end_s - 1.475).abs() < 1e-9);
    // Leading + trailing silence reported (both > 0.4s).
    assert!(
        edl.cut_ranges
            .iter()
            .any(|c| matches!(c.reason, CutReason::LeadingSilence))
    );
    assert!(
        edl.cut_ranges
            .iter()
            .any(|c| matches!(c.reason, CutReason::TrailingSilence))
    );
}

#[test]
fn filler_word_split_keeps() {
    // "hello uh world" → keep "hello" + "world", cut "uh".
    let wf = make_words(
        3.0,
        vec![
            word(0, "hello", 0.0, 1.0),
            word(1, "uh", 1.0, 1.5),
            word(2, "world", 1.5, 2.5),
        ],
    );
    let mut opts = opts_default();
    opts.silence_threshold_s = 0.4; // gap between "hello" end and "world" start = 0.5 → split
    let edl = compute_edl(&wf, &opts);
    // After filler removal, kept words "hello" (0..1) and "world" (1.5..2.5)
    // have a 0.5s gap > 0.4s threshold → 2 keep ranges.
    assert_eq!(edl.keep_ranges.len(), 2);
    let filler_cuts: Vec<_> = edl
        .cut_ranges
        .iter()
        .filter(|c| matches!(c.reason, CutReason::Filler { .. }))
        .collect();
    assert_eq!(filler_cuts.len(), 1);
}

#[test]
fn aggressive_cuts_pt_speech_crutches() {
    let wf = make_words(
        3.0,
        vec![
            word(0, "olá", 0.0, 0.5),
            word(1, "tipo", 0.5, 1.0),
            word(2, "mundo", 1.0, 2.0),
        ],
    );
    let mut opts = opts_default();
    opts.language = "pt".into();
    opts.aggressive = true;
    let edl = compute_edl(&wf, &opts);
    let filler_cuts: Vec<_> = edl
        .cut_ranges
        .iter()
        .filter(|c| matches!(c.reason, CutReason::Filler { .. }))
        .collect();
    assert_eq!(filler_cuts.len(), 1);
    let CutReason::Filler { word } = &filler_cuts[0].reason else {
        unreachable!()
    };
    assert_eq!(word, "tipo");
}

#[test]
fn conservative_pt_keeps_lucas_voice() {
    // "tá" is Lucas's signature — must NOT cut by default.
    let wf = make_words(
        2.0,
        vec![
            word(0, "olha", 0.0, 0.5),
            word(1, "tá", 0.5, 1.0),
            word(2, "bom", 1.0, 1.5),
        ],
    );
    let mut opts = opts_default();
    opts.language = "pt".into();
    let edl = compute_edl(&wf, &opts);
    let filler_cuts: Vec<_> = edl
        .cut_ranges
        .iter()
        .filter(|c| matches!(c.reason, CutReason::Filler { .. }))
        .collect();
    assert!(filler_cuts.is_empty(), "tá must not be a default-PT filler");
}

#[test]
fn end_le_start_word_skipped() {
    let wf = make_words(
        2.0,
        vec![
            word(0, "good", 0.0, 1.0),
            word(1, "bug", 1.0, 1.0), // end == start
            word(2, "world", 1.0, 1.5),
        ],
    );
    let edl = compute_edl(&wf, &opts_default());
    // Bug word is skipped — no filler cut, no impact on keep_ranges.
    assert!(
        !edl.cut_ranges
            .iter()
            .any(|c| matches!(&c.reason, CutReason::Filler { word } if word == "bug"))
    );
}

#[test]
fn below_min_keep_dropped() {
    // Two clean words, but silence between them creates two short ranges.
    let wf = make_words(
        2.0,
        vec![
            word(0, "a", 0.0, 0.1), // duration 0.1 < min_keep 0.3
            word(1, "b", 1.0, 1.1),
        ],
    );
    let edl = compute_edl(&wf, &opts_default());
    // Both ranges are too short.
    assert!(edl.keep_ranges.is_empty());
    let dropped: Vec<_> = edl
        .cut_ranges
        .iter()
        .filter(|c| matches!(c.reason, CutReason::BelowMinKeep))
        .collect();
    assert_eq!(dropped.len(), 2);
}

#[test]
fn fillers_override_replaces_built_in() {
    let wf = make_words(
        2.0,
        vec![
            word(0, "boom", 0.0, 0.5),
            word(1, "uh", 0.5, 1.0), // would be cut by default
            word(2, "world", 1.0, 1.5),
        ],
    );
    let mut opts = opts_default();
    opts.fillers_override = Some(FillerSet::from_lines(["boom"], false));
    let edl = compute_edl(&wf, &opts);
    let cut_words: Vec<&str> = edl
        .cut_ranges
        .iter()
        .filter_map(|c| match &c.reason {
            CutReason::Filler { word } => Some(word.as_str()),
            _ => None,
        })
        .collect();
    // Override: only "boom" is a filler now; "uh" passes through.
    assert_eq!(cut_words, vec!["boom"]);
}

#[test]
fn keep_ranges_sorted_and_disjoint() {
    let wf = make_words(
        10.0,
        vec![
            word(0, "alpha", 0.5, 1.5),
            word(1, "beta", 3.0, 4.0),
            word(2, "gamma", 6.0, 7.0),
        ],
    );
    let edl = compute_edl(&wf, &opts_default());
    assert_eq!(edl.keep_ranges.len(), 3);
    for pair in edl.keep_ranges.windows(2) {
        assert!(pair[0].end_s <= pair[1].start_s, "keep ranges overlap");
    }
}

#[test]
fn snapshot_canonical_20_words() {
    // 20-word fixture: leading silence, one filler, mid-silence gap,
    // trailing silence. Locks the algorithm output.
    let mut words = Vec::new();
    let phrases = [
        "hello", "this", "is", "the", "first", "phrase", "uh", "and", "then", "the", "second",
        "phrase", "comes", "later", "with", "more", "words", "to", "fill", "out",
    ];
    let mut t = 1.0; // 1.0s leading silence
    for (i, w) in phrases.iter().enumerate() {
        let dur = 0.4_f64;
        // Insert a 1.0s silence gap between phrase 6 and 7.
        if i == 8 {
            t += 1.0;
        }
        words.push(word(i, w, t, t + dur));
        t += dur + 0.05; // 50ms inter-word
    }
    let wf = make_words(t + 1.5, words); // 1.5s trailing silence
    let edl = compute_edl(&wf, &opts_default());
    insta::assert_json_snapshot!(edl);
}
