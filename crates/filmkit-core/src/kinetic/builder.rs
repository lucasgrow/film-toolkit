//! ASS file builder.
//!
//! Emits a minimal but valid ASS (Advanced SubStation Alpha) document. Each
//! word becomes a `Dialogue` event visible exactly for its `[start, end]`
//! span; the current-word scale + highlight colour are applied per word.

use std::fmt::Write as _;

use crate::schema::Word;

use super::chunker::Chunk;
use super::highlights::{HighlightsFile, normalise};
use super::preset::KineticPreset;

/// Build an ASS file from the given inputs.
pub fn build_ass(
    words: &[Word],
    highlights: &HighlightsFile,
    preset: &KineticPreset,
    canvas_width: u32,
    canvas_height: u32,
) -> String {
    let chunks = super::chunker::chunk_words(words, &preset.layout);
    let mut out = String::new();
    write_header(&mut out, preset, canvas_width, canvas_height);
    for chunk in &chunks {
        write_chunk(&mut out, chunk, highlights, preset);
    }
    out
}

fn write_header(out: &mut String, preset: &KineticPreset, width: u32, height: u32) {
    out.push_str("[Script Info]\n");
    out.push_str("ScriptType: v4.00+\n");
    let _ = writeln!(out, "PlayResX: {width}");
    let _ = writeln!(out, "PlayResY: {height}");
    out.push_str("ScaledBorderAndShadow: yes\n\n");

    out.push_str("[V4+ Styles]\n");
    out.push_str("Format: Name, Fontname, Fontsize, PrimaryColour, OutlineColour, BackColour, BorderStyle, Outline, Shadow, Alignment, MarginV\n");
    let align = match preset.position.align.as_str() {
        "left" => 1,
        "right" => 3,
        _ => 2,
    };
    let vertical = match preset.position.anchor.as_str() {
        "top" => align + 6,    // ASS 7/8/9
        "center" => align + 3, // ASS 4/5/6
        _ => align,            // bottom 1/2/3
    };
    let margin_v = (preset.position.margin_v_pct * height / 100).max(10);
    let shadow_color = preset
        .default_style
        .shadow_color
        .as_deref()
        .unwrap_or("#000000");
    let shadow_depth = preset.default_style.shadow_strength.max(0.0);
    let _ = writeln!(
        out,
        "Style: Default,{font},{size},{fill},{stroke},{back},1,{stroke_w},{shadow},{align},{margin_v}",
        font = preset.typography.font,
        size = preset.typography.size,
        fill = to_ass_color(&preset.default_style.color),
        stroke = to_ass_color(&preset.default_style.stroke_color),
        back = to_ass_color(shadow_color),
        stroke_w = preset.default_style.stroke_width,
        shadow = shadow_depth,
        align = vertical,
    );
    out.push('\n');
    out.push_str("[Events]\n");
    out.push_str(
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
    );
}

fn write_chunk(
    out: &mut String,
    chunk: &Chunk,
    highlights: &HighlightsFile,
    preset: &KineticPreset,
) {
    for active_idx in 0..chunk.words.len() {
        let active = &chunk.words[active_idx];
        let text = render_line(&chunk.words, active_idx, highlights, preset);
        let _ = writeln!(
            out,
            "Dialogue: 0,{start},{end},Default,,0,0,0,,{text}",
            start = format_ts(active.start),
            end = format_ts(active.end),
        );
    }
}

fn render_line(
    words: &[Word],
    active_idx: usize,
    highlights: &HighlightsFile,
    preset: &KineticPreset,
) -> String {
    let mut out = String::new();
    // Line-level overrides: blur is applied per-line via `\be` before any
    // word tokens, so every word in the chunk inherits the effect.
    if let Some(blur) = preset.default_style.blur.filter(|&b| b > 0) {
        let _ = write!(out, "{{\\be{blur}}}");
    }
    for (idx, word) in words.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let highlight_color = match_color(&word.word, highlights, preset);
        let is_active = idx == active_idx;

        let color = if let Some(c) = highlight_color {
            Some(c)
        } else if is_active {
            Some(preset.current_word.color.as_str())
        } else {
            None
        };

        let mut overrides = String::new();
        if is_active {
            let scale = preset.current_word.scale;
            if (scale - 1.0).abs() > f64::EPSILON {
                let pct = (scale * 100.0).round() as u32;
                let _ = write!(overrides, "\\fscx{pct}\\fscy{pct}");
            }
            if preset.current_word.underline {
                overrides.push_str("\\u1");
            }
            if preset.current_word.bold {
                overrides.push_str("\\b1");
            }
        }
        if let Some(c) = color {
            let _ = write!(overrides, "\\c{}", to_ass_color(c));
        }
        if !overrides.is_empty() {
            let _ = write!(out, "{{{overrides}}}");
        }

        out.push_str(word.word.trim());

        // Reset anything we enabled for this active word.
        if is_active {
            let mut reset = String::new();
            let scale = preset.current_word.scale;
            if (scale - 1.0).abs() > f64::EPSILON {
                reset.push_str("\\fscx100\\fscy100");
            }
            if preset.current_word.underline {
                reset.push_str("\\u0");
            }
            if preset.current_word.bold {
                reset.push_str("\\b0");
            }
            if color.is_some() {
                reset.push_str("\\c&HFFFFFF&");
            }
            if !reset.is_empty() {
                let _ = write!(out, "{{{reset}}}");
            }
        } else if color.is_some() {
            out.push_str("{\\c&HFFFFFF&}");
        }
    }
    out
}

fn match_color<'a>(
    word: &str,
    highlights: &HighlightsFile,
    preset: &'a KineticPreset,
) -> Option<&'a str> {
    let normalised = normalise(word);
    for (color_name, keywords) in &highlights.highlights {
        if keywords.iter().any(|kw| normalise(kw) == normalised) {
            return preset.colors.get(color_name).map(String::as_str);
        }
    }
    None
}

fn format_ts(seconds: f64) -> String {
    let total_cs = (seconds * 100.0).round() as u64;
    let hours = total_cs / 360_000;
    let minutes = (total_cs / 6_000) % 60;
    let secs = (total_cs / 100) % 60;
    let cs = total_cs % 100;
    format!("{hours}:{minutes:02}:{secs:02}.{cs:02}")
}

fn to_ass_color(rgb: &str) -> String {
    // ASS uses &HBBGGRR& — parse our `#RRGGBB` and reorder.
    let rgb = rgb.trim_start_matches('#');
    if rgb.len() < 6 {
        return "&HFFFFFF&".to_string();
    }
    let r = &rgb[0..2];
    let g = &rgb[2..4];
    let b = &rgb[4..6];
    format!("&H{b}{g}{r}&").to_ascii_uppercase()
}
