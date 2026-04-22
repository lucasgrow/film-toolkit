//! `highlights.json` — keyword colouring rules for kinetic captions.

use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `highlights.json` schema (PRD Contract 3).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
pub struct HighlightsFile {
    /// Schema version; must equal `"1.0"`.
    #[serde(default = "default_schema_version")]
    pub schema_version: String,
    /// Color name → list of single-word keywords to highlight.
    #[serde(default)]
    pub highlights: HashMap<String, Vec<String>>,
    /// Color name → list of multi-word phrases to highlight. Matches must
    /// appear as consecutive spoken words.
    #[serde(default)]
    pub phrases: HashMap<String, Vec<String>>,
}

fn default_schema_version() -> String {
    "1.0".to_string()
}

/// Normalise a word for case-insensitive, punctuation-stripped matching.
#[must_use]
pub fn normalise(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}
