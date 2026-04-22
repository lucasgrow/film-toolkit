//! Extract `**bolded**` words from a Markdown script.
//!
//! The extracted tokens are assembled into a [`HighlightsFile`] with a single
//! `yellow` color list, mirroring PRD decision 9b's "Markdown-as-sugar" path.

use filmkit_core::kinetic::HighlightsFile;

/// Parse a Markdown document and collect every `**word**` token into a
/// [`HighlightsFile`] under the `yellow` color.
#[must_use]
pub fn extract_highlights(markdown: &str) -> HighlightsFile {
    let mut yellow = Vec::new();
    let bytes = markdown.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if &bytes[i..i + 2] == b"**" {
            let start = i + 2;
            if let Some(end) = find_close(&bytes[start..]) {
                let inner = std::str::from_utf8(&bytes[start..start + end])
                    .unwrap_or("")
                    .trim();
                if !inner.is_empty() && !inner.contains('\n') {
                    yellow.push(inner.to_string());
                }
                i = start + end + 2;
                continue;
            }
        }
        i += 1;
    }

    let mut h = HighlightsFile {
        schema_version: "1.0".to_string(),
        ..HighlightsFile::default()
    };
    if !yellow.is_empty() {
        h.highlights.insert("yellow".to_string(), yellow);
    }
    h
}

fn find_close(rest: &[u8]) -> Option<usize> {
    let mut i = 0;
    while i + 1 < rest.len() {
        if &rest[i..i + 2] == b"**" {
            return Some(i);
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_single_word() {
        let h = extract_highlights("The sultan **recusou** the proposal.");
        let y = h.highlights.get("yellow").unwrap();
        assert_eq!(y, &vec!["recusou".to_string()]);
    }

    #[test]
    fn extracts_multiple_words() {
        let h = extract_highlights("Ele **duvidava** porque tinha **medo**.");
        let y = h.highlights.get("yellow").unwrap();
        assert_eq!(y, &vec!["duvidava".to_string(), "medo".to_string()]);
    }

    #[test]
    fn ignores_bold_spanning_newlines() {
        let h = extract_highlights("linha **um\ndois** linha");
        assert!(!h.highlights.contains_key("yellow"));
    }

    #[test]
    fn empty_input_yields_empty_highlights() {
        let h = extract_highlights("nada especial aqui");
        assert!(h.highlights.is_empty());
    }
}
