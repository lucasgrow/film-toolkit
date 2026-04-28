//! Silence-gap detection on a [`WordsFile`](crate::schema::WordsFile).
//!
//! A "gap" is any continuous slice of the source not covered by a kept word.
//! There are three kinds, all reported as [`SilenceGap`] entries with the
//! matching [`GapKind`]:
//!
//! - **leading** — `0.0 .. first_word.start` if it exceeds the threshold.
//! - **inter-word** — between two consecutive kept words.
//! - **trailing** — `last_word.end .. source_duration_s` if it exceeds the
//!   threshold.
//!
//! This module is purely geometric. It does not know about filler words;
//! callers in [`super`] are expected to filter `words` first so that only
//! kept words feed the gap detector.

use crate::schema::Word;

/// Classification of a [`SilenceGap`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapKind {
    /// Silence at the head of the source before the first kept word.
    Leading,
    /// Silence between two consecutive kept words.
    Inter,
    /// Silence at the tail of the source after the last kept word.
    Trailing,
}

/// One silence range on the source timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct SilenceGap {
    /// Start time (inclusive) on the source timeline.
    pub start_s: f64,
    /// End time (exclusive) on the source timeline.
    pub end_s: f64,
    /// What kind of gap this is.
    pub kind: GapKind,
}

/// Detect every silence gap longer than `threshold_s`.
///
/// `words` must be sorted by `start`; out-of-order words are not handled and
/// will produce noisy gaps. `source_duration_s` is the total source length and
/// is used to detect trailing silence.
#[must_use]
pub fn detect_gaps(words: &[Word], source_duration_s: f64, threshold_s: f64) -> Vec<SilenceGap> {
    let mut gaps = Vec::new();
    if words.is_empty() {
        // Nothing to keep → entire source is one trailing gap (caller decides).
        if source_duration_s > 0.0 {
            gaps.push(SilenceGap {
                start_s: 0.0,
                end_s: source_duration_s,
                kind: GapKind::Trailing,
            });
        }
        return gaps;
    }

    let first = &words[0];
    if first.start >= threshold_s {
        gaps.push(SilenceGap {
            start_s: 0.0,
            end_s: first.start,
            kind: GapKind::Leading,
        });
    }

    for pair in words.windows(2) {
        let prev_end = pair[0].end;
        let next_start = pair[1].start;
        if next_start - prev_end > threshold_s {
            gaps.push(SilenceGap {
                start_s: prev_end,
                end_s: next_start,
                kind: GapKind::Inter,
            });
        }
    }

    let last_end = words.last().expect("non-empty checked above").end;
    if source_duration_s - last_end > threshold_s {
        gaps.push(SilenceGap {
            start_s: last_end,
            end_s: source_duration_s,
            kind: GapKind::Trailing,
        });
    }

    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(idx: usize, start: f64, end: f64) -> Word {
        Word {
            idx,
            word: format!("w{idx}"),
            start,
            end,
            confidence: 1.0,
        }
    }

    #[test]
    fn empty_words_returns_full_source_as_trailing() {
        let gaps = detect_gaps(&[], 5.0, 0.4);
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].kind, GapKind::Trailing);
        assert_eq!(gaps[0].start_s, 0.0);
        assert_eq!(gaps[0].end_s, 5.0);
    }

    #[test]
    fn empty_words_zero_duration_no_gaps() {
        assert!(detect_gaps(&[], 0.0, 0.4).is_empty());
    }

    #[test]
    fn leading_silence_above_threshold_reported() {
        let words = vec![word(0, 1.0, 2.0)];
        let gaps = detect_gaps(&words, 3.0, 0.4);
        assert_eq!(gaps[0].kind, GapKind::Leading);
        assert_eq!(gaps[0].start_s, 0.0);
        assert_eq!(gaps[0].end_s, 1.0);
    }

    #[test]
    fn leading_silence_below_threshold_skipped() {
        let words = vec![word(0, 0.2, 2.0)];
        let gaps = detect_gaps(&words, 3.0, 0.4);
        assert!(gaps.iter().all(|g| g.kind != GapKind::Leading));
    }

    #[test]
    fn inter_word_gap_detected() {
        let words = vec![word(0, 0.0, 1.0), word(1, 2.0, 3.0)];
        let gaps = detect_gaps(&words, 4.0, 0.4);
        let inter: Vec<_> = gaps.iter().filter(|g| g.kind == GapKind::Inter).collect();
        assert_eq!(inter.len(), 1);
        assert_eq!(inter[0].start_s, 1.0);
        assert_eq!(inter[0].end_s, 2.0);
    }

    #[test]
    fn inter_word_below_threshold_skipped() {
        let words = vec![word(0, 0.0, 1.0), word(1, 1.2, 2.0)];
        let gaps = detect_gaps(&words, 3.0, 0.4);
        assert!(gaps.iter().all(|g| g.kind != GapKind::Inter));
    }

    #[test]
    fn trailing_silence_reported() {
        let words = vec![word(0, 0.0, 1.0)];
        let gaps = detect_gaps(&words, 5.0, 0.4);
        let trailing: Vec<_> = gaps
            .iter()
            .filter(|g| g.kind == GapKind::Trailing)
            .collect();
        assert_eq!(trailing.len(), 1);
        assert_eq!(trailing[0].start_s, 1.0);
        assert_eq!(trailing[0].end_s, 5.0);
    }

    #[test]
    fn three_kinds_in_one_pass() {
        let words = vec![word(0, 1.0, 2.0), word(1, 3.0, 4.0)];
        let gaps = detect_gaps(&words, 6.0, 0.4);
        assert_eq!(gaps.len(), 3);
        assert_eq!(gaps[0].kind, GapKind::Leading);
        assert_eq!(gaps[1].kind, GapKind::Inter);
        assert_eq!(gaps[2].kind, GapKind::Trailing);
    }
}
