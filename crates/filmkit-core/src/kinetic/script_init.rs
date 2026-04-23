//! Build a [`CaptionsScript`] from a [`WordsFile`] + a preset.
//!
//! This is the "init" step of the captions workflow: raw transcription
//! tokens get grouped into chunks, default styling gets pulled from the
//! preset, and the result is serialized as an editable `captions.json`.

use crate::schema::{Word, WordsFile};

use super::chunker::chunk_words;
use super::preset::KineticPreset;
use super::script::{
    Canvas, CaptionsScript, Chunk, Defaults, DisplayMode, Position, ScriptWord, Shadow, Stroke,
};

/// Produce an editable [`CaptionsScript`] from transcribed words + a preset.
#[must_use]
pub fn init_script(
    words: &WordsFile,
    preset: &KineticPreset,
    canvas_width: u32,
    canvas_height: u32,
) -> CaptionsScript {
    let chunks_raw = chunk_words(&words.words, &preset.layout);
    let chunks: Vec<Chunk> = chunks_raw
        .into_iter()
        .enumerate()
        .map(|(idx, c)| Chunk {
            id: format!("c{idx}"),
            start: c.start,
            end: c.end,
            display: None,
            position: None,
            style_override: None,
            words: c.words.into_iter().map(to_script_word).collect(),
        })
        .collect();

    CaptionsScript {
        schema_version: "1.0".to_string(),
        canvas: Canvas {
            width: canvas_width,
            height: canvas_height,
        },
        preset: Some(preset.meta.name.clone()),
        defaults: Defaults {
            display: DisplayMode::Karaoke,
            position: Position {
                anchor: preset.position.anchor.clone(),
                y_offset: 0,
                x_offset: 0,
            },
            font: preset.typography.font.clone(),
            size: preset.typography.size,
            color: preset.default_style.color.clone(),
            stroke: Some(Stroke {
                width: preset.default_style.stroke_width,
                color: preset.default_style.stroke_color.clone(),
            }),
            shadow: Some(Shadow {
                depth: preset.default_style.shadow_strength,
                color: preset
                    .default_style
                    .shadow_color
                    .clone()
                    .unwrap_or_else(|| "#000000".to_string()),
                blur: None,
            }),
            blur: preset.default_style.blur,
        },
        chunks,
    }
}

fn to_script_word(w: Word) -> ScriptWord {
    ScriptWord {
        word: w.word.trim().to_string(),
        start: w.start,
        end: w.end,
        style: None,
    }
}
