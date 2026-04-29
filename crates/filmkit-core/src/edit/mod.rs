//! Compute an [`EdlFile`] from a [`WordsFile`] by detecting filler words and
//! silence gaps. Pure CPU-bound transformation; no I/O, no FFmpeg, no network.
//!
//! Pipeline (single linear pass over the words plus one merge step):
//!
//! 1. Mark each word as **kept** or **filler-cut** via [`fillers::FillerSet`].
//! 2. Build provisional `keep_ranges` from runs of consecutive kept words.
//! 3. Insert silence cuts (leading, inter-word, trailing) via
//!    [`silence::detect_gaps`] over the kept words.
//! 4. Drop `keep_ranges` shorter than `min_keep_s`, recording each as a
//!    [`CutReason::BelowMinKeep`] cut.
//! 5. Pad each kept range inward by `min_gap_s / 2` on each side so adjacent
//!    cuts have head-room (anti-click protection).

pub mod apply;
pub mod fillers;
pub mod silence;

#[cfg(test)]
mod tests;

pub use apply::{ApplyError, ApplyOptions, ApplyOutcome, apply_edl};

use crate::schema::{CutRange, CutReason, EdlFile, KeepRange, Word, WordsFile};

use self::fillers::FillerSet;
use self::silence::{GapKind, detect_gaps};

/// Tunable knobs for [`compute_edl`].
#[derive(Debug, Clone)]
pub struct EditOptions {
    /// Inter-word gap above this duration (seconds) is cut as silence.
    pub silence_threshold_s: f64,
    /// Keep ranges shorter than this (seconds) are dropped.
    pub min_keep_s: f64,
    /// Padding (seconds) shrunk off each side of every keep range.
    pub min_gap_s: f64,
    /// ISO 639-1 language code for the default filler list.
    pub language: String,
    /// Include the aggressive filler tier (`like`, `tipo`, `né`, etc.).
    pub aggressive: bool,
    /// Override the built-in filler list entirely (e.g. from `--fillers-file`).
    pub fillers_override: Option<FillerSet>,
}

impl Default for EditOptions {
    fn default() -> Self {
        Self {
            silence_threshold_s: 0.4,
            min_keep_s: 0.3,
            min_gap_s: 0.05,
            language: "en".to_string(),
            aggressive: false,
            fillers_override: None,
        }
    }
}

/// Compute an [`EdlFile`] from a [`WordsFile`] under the given [`EditOptions`].
///
/// `keep_ranges` is the load-bearing output; `cut_ranges` is informative and
/// covers every dropped slice with its [`CutReason`].
#[must_use]
pub fn compute_edl(words: &WordsFile, opts: &EditOptions) -> EdlFile {
    let fillers = opts
        .fillers_override
        .clone()
        .unwrap_or_else(|| FillerSet::for_language(&opts.language, opts.aggressive));

    // Step 1: classify each word, drop transcript artifacts (end <= start).
    let mut keeps: Vec<&Word> = Vec::with_capacity(words.words.len());
    let mut filler_cuts: Vec<CutRange> = Vec::new();
    for w in &words.words {
        if w.end <= w.start {
            continue; // Transcript bug — skip silently; warn handled at CLI layer.
        }
        if fillers.contains(&w.word) {
            filler_cuts.push(CutRange {
                start_s: w.start,
                end_s: w.end,
                reason: CutReason::Filler {
                    word: w.word.clone(),
                },
            });
        } else {
            keeps.push(w);
        }
    }

    // Step 2: build runs of consecutive keeps separated by silence > threshold
    // OR by a filler cut between them.
    let mut keep_ranges: Vec<KeepRange> = Vec::new();
    let mut iter = keeps.iter();
    if let Some(first) = iter.next() {
        let mut cur_start = first.start;
        let mut cur_end = first.end;
        for w in iter {
            // Break on silence gap (covers both inter-word silence AND a filler
            // word landing between two keeps — its [start, end] becomes the
            // gap, which will exceed threshold for any non-trivial filler).
            if w.start - cur_end > opts.silence_threshold_s {
                keep_ranges.push(KeepRange {
                    start_s: cur_start,
                    end_s: cur_end,
                });
                cur_start = w.start;
                cur_end = w.end;
            } else {
                cur_end = w.end;
            }
        }
        keep_ranges.push(KeepRange {
            start_s: cur_start,
            end_s: cur_end,
        });
    }

    // Step 3: silence cuts (over kept words only).
    let kept_words: Vec<Word> = keeps.iter().map(|w| (*w).clone()).collect();
    let gaps = detect_gaps(
        &kept_words,
        words.audio_duration_s,
        opts.silence_threshold_s,
    );

    let mut cut_ranges: Vec<CutRange> = filler_cuts;
    for g in gaps {
        cut_ranges.push(CutRange {
            start_s: g.start_s,
            end_s: g.end_s,
            reason: match g.kind {
                GapKind::Leading => CutReason::LeadingSilence,
                GapKind::Inter => CutReason::Silence,
                GapKind::Trailing => CutReason::TrailingSilence,
            },
        });
    }

    // Step 4: drop ranges shorter than min_keep_s.
    let half_pad = opts.min_gap_s / 2.0;
    let mut final_keeps: Vec<KeepRange> = Vec::with_capacity(keep_ranges.len());
    for r in keep_ranges {
        let dur = r.end_s - r.start_s;
        if dur < opts.min_keep_s {
            cut_ranges.push(CutRange {
                start_s: r.start_s,
                end_s: r.end_s,
                reason: CutReason::BelowMinKeep,
            });
            continue;
        }
        // Step 5: shrink by half_pad on each side. Skip shrink if it would
        // collapse the range below min_keep_s.
        let padded_start = r.start_s + half_pad;
        let padded_end = r.end_s - half_pad;
        if padded_end - padded_start >= opts.min_keep_s {
            final_keeps.push(KeepRange {
                start_s: padded_start,
                end_s: padded_end,
            });
        } else {
            final_keeps.push(r);
        }
    }

    cut_ranges.sort_by(|a, b| {
        a.start_s
            .partial_cmp(&b.start_s)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    final_keeps.sort_by(|a, b| {
        a.start_s
            .partial_cmp(&b.start_s)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    EdlFile {
        schema_version: "1.0".to_string(),
        source_path: words.audio_path.clone(),
        source_duration_s: words.audio_duration_s,
        keep_ranges: final_keeps,
        cut_ranges,
    }
}
