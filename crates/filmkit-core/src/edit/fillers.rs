//! Filler-word detection.
//!
//! Maintains language-specific lists of words that should be cut from the
//! source. Two tiers per language:
//!
//! - **conservative** — pure interjections (`uh`, `um`, `eh`). Always cut.
//! - **aggressive** — speech crutches (`like`, `tipo`, `né`). Opt-in via
//!   `EditOptions::aggressive`.
//!
//! Lists are embedded at compile time via `include_str!`. The format is one
//! word per line; blank lines and `#`-comments are ignored; a literal line
//! `[aggressive]` separates the two tiers within a single file.

use std::collections::HashSet;

const FILLERS_EN: &str = include_str!("presets/fillers-en.txt");
const FILLERS_PT: &str = include_str!("presets/fillers-pt.txt");

/// A normalized set of filler words for fast `O(1)` membership tests.
#[derive(Debug, Clone, Default)]
pub struct FillerSet {
    inner: HashSet<String>,
}

impl FillerSet {
    /// Build a filler set for `language` (ISO 639-1 code). Unknown codes fall
    /// back to English. When `aggressive` is `true`, speech crutches are
    /// included on top of the conservative interjections.
    #[must_use]
    pub fn for_language(language: &str, aggressive: bool) -> Self {
        let raw = match language.to_ascii_lowercase().as_str() {
            "pt" | "pt-br" | "pt_br" => FILLERS_PT,
            _ => FILLERS_EN,
        };
        Self::from_preset(raw, aggressive)
    }

    /// Parse a preset file (same format as the embedded ones). `aggressive`
    /// controls whether the `[aggressive]` section is included.
    #[must_use]
    pub fn from_preset(text: &str, aggressive: bool) -> Self {
        let mut inner = HashSet::new();
        let mut in_aggressive = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.eq_ignore_ascii_case("[aggressive]") {
                in_aggressive = true;
                continue;
            }
            if in_aggressive && !aggressive {
                continue;
            }
            inner.insert(normalize(line));
        }
        Self { inner }
    }

    /// Build a filler set from an explicit list of words (e.g. `--fillers-file`).
    /// All entries are normalized; any `[aggressive]` section header is honored
    /// the same way as in [`FillerSet::from_preset`].
    #[must_use]
    pub fn from_lines<I, S>(lines: I, aggressive: bool) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let joined = lines
            .into_iter()
            .map(|s| s.as_ref().to_owned())
            .collect::<Vec<_>>()
            .join("\n");
        Self::from_preset(&joined, aggressive)
    }

    /// `true` if `word` (case- and punctuation-insensitive) matches the set.
    #[must_use]
    pub fn contains(&self, word: &str) -> bool {
        self.inner.contains(&normalize(word))
    }

    /// Number of distinct filler entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// `true` if the set contains zero entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

/// Lowercase + strip surrounding ASCII punctuation so transcript artifacts
/// like `"Uh,"` or `"UH..."` collapse to the canonical `"uh"`.
fn normalize(word: &str) -> String {
    word.trim()
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '-')
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_conservative_default() {
        let f = FillerSet::for_language("en", false);
        assert!(f.contains("uh"));
        assert!(f.contains("um"));
        assert!(f.contains("hmm"));
        assert!(!f.contains("like"));
        assert!(!f.contains("basically"));
    }

    #[test]
    fn english_aggressive_includes_crutches() {
        let f = FillerSet::for_language("en", true);
        assert!(f.contains("uh"));
        assert!(f.contains("like"));
        assert!(f.contains("basically"));
    }

    #[test]
    fn portuguese_default_excludes_lucas_voice() {
        let f = FillerSet::for_language("pt", false);
        assert!(f.contains("uh"));
        assert!(f.contains("eh"));
        assert!(!f.contains("tá"));
        assert!(!f.contains("né"));
        assert!(!f.contains("tipo"));
    }

    #[test]
    fn portuguese_aggressive_cuts_crutches() {
        let f = FillerSet::for_language("pt", true);
        assert!(f.contains("tá"));
        assert!(f.contains("né"));
        assert!(f.contains("tipo"));
    }

    #[test]
    fn unknown_language_falls_back_to_english() {
        let f = FillerSet::for_language("zz", false);
        assert!(f.contains("uh"));
    }

    #[test]
    fn match_is_case_and_punctuation_insensitive() {
        let f = FillerSet::for_language("en", false);
        assert!(f.contains("Uh"));
        assert!(f.contains("UM,"));
        assert!(f.contains("...uh..."));
        assert!(f.contains("Hmm?"));
    }

    #[test]
    fn from_lines_overrides_preset() {
        let f = FillerSet::from_lines(["foo", "bar"], false);
        assert_eq!(f.len(), 2);
        assert!(f.contains("foo"));
        assert!(f.contains("bar"));
        assert!(!f.contains("uh"));
    }

    #[test]
    fn aggressive_section_in_user_file_respected() {
        let preset = "always\n[aggressive]\nsometimes\n";
        let conservative = FillerSet::from_preset(preset, false);
        assert!(conservative.contains("always"));
        assert!(!conservative.contains("sometimes"));
        let agg = FillerSet::from_preset(preset, true);
        assert!(agg.contains("sometimes"));
    }
}
