//! Group [`Word`]s into caption chunks following a preset's layout rules.

use crate::schema::Word;

use super::preset::Layout;

/// One visible caption block.
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    /// Words in display order.
    pub words: Vec<Word>,
    /// Start time (seconds).
    pub start: f64,
    /// End time (seconds).
    pub end: f64,
}

/// Group words into chunks using the given layout rules.
pub fn chunk_words(words: &[Word], layout: &Layout) -> Vec<Chunk> {
    let mut out: Vec<Chunk> = Vec::new();
    let mut current: Vec<Word> = Vec::new();
    let mut current_chars = 0usize;

    for word in words {
        let word_chars = word.word.trim().chars().count() + 1; // +1 for separator
        let would_exceed_words = current.len() + 1 > layout.max_words_per_line;
        let would_exceed_chars = current_chars + word_chars > layout.max_chars_per_line;
        let would_exceed_dur = current
            .first()
            .is_some_and(|first| word.end - first.start > layout.max_chunk_duration_s);
        let prev_ends_sentence = current
            .last()
            .is_some_and(|w| ends_sentence(&w.word) && layout.break_on_sentence);

        if (would_exceed_words || would_exceed_chars || would_exceed_dur || prev_ends_sentence)
            && !current.is_empty()
        {
            out.push(build_chunk(std::mem::take(&mut current)));
            current_chars = 0;
        }

        current.push(word.clone());
        current_chars += word_chars;
    }

    if !current.is_empty() {
        out.push(build_chunk(current));
    }

    // Merge chunks shorter than the minimum duration.
    merge_short_chunks(&mut out, layout.min_chunk_duration_s);
    out
}

fn build_chunk(words: Vec<Word>) -> Chunk {
    let start = words.first().map(|w| w.start).unwrap_or(0.0);
    let end = words.last().map(|w| w.end).unwrap_or(0.0);
    Chunk { words, start, end }
}

fn ends_sentence(word: &str) -> bool {
    word.trim_end().ends_with(['.', '!', '?', ';'])
}

fn merge_short_chunks(chunks: &mut Vec<Chunk>, min_dur: f64) {
    let mut i = 0;
    while i + 1 < chunks.len() {
        let chunk_dur = chunks[i].end - chunks[i].start;
        if chunk_dur < min_dur {
            let mut next = chunks.remove(i + 1);
            chunks[i].words.append(&mut next.words);
            chunks[i].end = next.end;
        } else {
            i += 1;
        }
    }
}
