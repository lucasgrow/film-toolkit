//! Render a [`CaptionsScript`] into an ASS document.
//!
//! Handles the 3 MVP display modes (`full_chunk`, `karaoke`, `word_by_word`)
//! plus 3 entry animations (`pop`, `fade`, `slide`) via ASS `\t(...)` and
//! `\move(...)` overrides.

use std::fmt::Write as _;

use super::script::{
    Animation, CaptionsScript, Chunk, Defaults, DisplayMode, Position, ScriptWord, Shadow, Stroke,
    StyleOverride, WordStyle,
};

/// Render the script to an ASS document.
#[must_use]
pub fn render_script(script: &CaptionsScript) -> String {
    let mut out = String::new();
    write_header(&mut out, script);
    for chunk in &script.chunks {
        write_chunk(&mut out, chunk, &script.defaults, script.canvas.height);
    }
    out
}

fn write_header(out: &mut String, script: &CaptionsScript) {
    out.push_str("[Script Info]\n");
    out.push_str("ScriptType: v4.00+\n");
    let _ = writeln!(out, "PlayResX: {}", script.canvas.width);
    let _ = writeln!(out, "PlayResY: {}", script.canvas.height);
    out.push_str("ScaledBorderAndShadow: yes\n\n");

    out.push_str("[V4+ Styles]\n");
    out.push_str("Format: Name, Fontname, Fontsize, PrimaryColour, OutlineColour, BackColour, BorderStyle, Outline, Shadow, Alignment, MarginV\n");
    let defaults = &script.defaults;
    let align = 2; // ASS center — horizontal offsets come from \pos overrides.
    let vertical = match defaults.position.anchor.as_str() {
        "top" => align + 6,
        "center" => align + 3,
        _ => align,
    };
    let stroke_w = defaults.stroke.as_ref().map_or(0, |s| s.width);
    let stroke_c = defaults
        .stroke
        .as_ref()
        .map_or("#000000", |s| s.color.as_str());
    let shadow_depth = defaults.shadow.as_ref().map_or(0.0, |s| s.depth);
    let shadow_c = defaults
        .shadow
        .as_ref()
        .map_or("#000000", |s| s.color.as_str());
    let _ = writeln!(
        out,
        "Style: Default,{font},{size},{fill},{stroke},{back},1,{stroke_w},{shadow},{align},40",
        font = defaults.font,
        size = defaults.size,
        fill = to_ass_color(&defaults.color),
        stroke = to_ass_color(stroke_c),
        back = to_ass_color(shadow_c),
        stroke_w = stroke_w,
        shadow = shadow_depth,
        align = vertical,
    );
    out.push('\n');
    out.push_str("[Events]\n");
    out.push_str(
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
    );
}

fn write_chunk(out: &mut String, chunk: &Chunk, defaults: &Defaults, canvas_h: u32) {
    let display = chunk.display.unwrap_or(defaults.display);
    let position = chunk.position.as_ref().unwrap_or(&defaults.position);

    match display {
        DisplayMode::FullChunk => emit_full_chunk(out, chunk, defaults, position, canvas_h),
        DisplayMode::Karaoke => emit_karaoke(out, chunk, defaults, position, canvas_h),
        DisplayMode::WordByWord => emit_word_by_word(out, chunk, defaults, position, canvas_h),
    }
}

/// FullChunk: every word of the chunk visible for [chunk.start, chunk.end].
/// Active word (the one being spoken at time t) gets its per-word overrides.
fn emit_full_chunk(
    out: &mut String,
    chunk: &Chunk,
    defaults: &Defaults,
    position: &Position,
    canvas_h: u32,
) {
    // We emit one Dialogue per word with start=word.start, end=word.end where
    // every word is rendered but the active one (this word's window) picks up
    // its style. Outside each word's window the previous Dialogue keeps the
    // other words rendered. To avoid flicker between segments, pin each
    // Dialogue to the full chunk duration and use \t(...) to swap active
    // styling — but for MVP we keep it simple and emit one Dialogue per word
    // duration.
    for active_idx in 0..chunk.words.len() {
        let active = &chunk.words[active_idx];
        let text = render_full_line(chunk, active_idx, defaults);
        let pos = position_override(position, canvas_h);
        let _ = writeln!(
            out,
            "Dialogue: 0,{start},{end},Default,,0,0,0,,{pos}{text}",
            start = format_ts(active.start),
            end = format_ts(active.end),
        );
    }
}

/// Karaoke: same as FullChunk but the active word picks up an animation (pop
/// by default) on entry, so the chunk feels alive even when the word only
/// recolours.
fn emit_karaoke(
    out: &mut String,
    chunk: &Chunk,
    defaults: &Defaults,
    position: &Position,
    canvas_h: u32,
) {
    for active_idx in 0..chunk.words.len() {
        let active = &chunk.words[active_idx];
        let text = render_karaoke_line(chunk, active_idx, defaults);
        let pos = position_override(position, canvas_h);
        let _ = writeln!(
            out,
            "Dialogue: 0,{start},{end},Default,,0,0,0,,{pos}{text}",
            start = format_ts(active.start),
            end = format_ts(active.end),
        );
    }
}

/// WordByWord: only the active word is visible; Dialogue is a single word per
/// event aligned to that word's time window.
fn emit_word_by_word(
    out: &mut String,
    chunk: &Chunk,
    defaults: &Defaults,
    position: &Position,
    canvas_h: u32,
) {
    for word in &chunk.words {
        let style = resolve_style(defaults, chunk.style_override.as_ref(), word.style.as_ref());
        let duration_ms = ((word.end - word.start) * 1000.0) as u32;
        let content = render_single_word(word, &style, duration_ms, true);
        let pos = position_override(position, canvas_h);
        let _ = writeln!(
            out,
            "Dialogue: 0,{start},{end},Default,,0,0,0,,{pos}{content}",
            start = format_ts(word.start),
            end = format_ts(word.end),
        );
    }
}

// ===== line builders =====

fn render_full_line(chunk: &Chunk, active_idx: usize, defaults: &Defaults) -> String {
    let mut out = String::new();
    for (idx, word) in chunk.words.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let is_active = idx == active_idx;
        let style = resolve_style(defaults, chunk.style_override.as_ref(), word.style.as_ref());
        append_styled_word(&mut out, word, &style, is_active, 0);
    }
    out
}

fn render_karaoke_line(chunk: &Chunk, active_idx: usize, defaults: &Defaults) -> String {
    let mut out = String::new();
    for (idx, word) in chunk.words.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let is_active = idx == active_idx;
        let style = resolve_style(defaults, chunk.style_override.as_ref(), word.style.as_ref());
        let active_duration_ms = if is_active {
            ((word.end - word.start) * 1000.0) as u32
        } else {
            0
        };
        append_styled_word(&mut out, word, &style, is_active, active_duration_ms);
    }
    out
}

fn render_single_word(
    word: &ScriptWord,
    style: &ResolvedStyle,
    duration_ms: u32,
    animated: bool,
) -> String {
    let mut out = String::new();
    let mut overrides = String::new();
    push_static_overrides(&mut overrides, style);
    if animated {
        push_animation(
            &mut overrides,
            word.style.as_ref().and_then(|s| s.animation),
            duration_ms,
        );
    }
    if !overrides.is_empty() {
        let _ = write!(out, "{{{overrides}}}");
    }
    out.push_str(word.word.trim());
    out
}

fn append_styled_word(
    out: &mut String,
    word: &ScriptWord,
    style: &ResolvedStyle,
    is_active: bool,
    active_duration_ms: u32,
) {
    let mut overrides = String::new();
    push_static_overrides(&mut overrides, style);
    if is_active {
        push_active_overrides(&mut overrides, style);
        push_animation(
            &mut overrides,
            word.style.as_ref().and_then(|s| s.animation),
            active_duration_ms,
        );
    }
    if !overrides.is_empty() {
        let _ = write!(out, "{{{overrides}}}");
    }
    out.push_str(word.word.trim());
    // Reset anything we pushed so subsequent words fall back to Default.
    if !overrides.is_empty() {
        out.push_str("{\\r}");
    }
}

// ===== override emitters =====

fn push_static_overrides(out: &mut String, style: &ResolvedStyle) {
    if let Some(color) = &style.color {
        let _ = write!(out, "\\c{}", to_ass_color(color));
    }
    if let Some(font) = &style.font {
        let _ = write!(out, "\\fn{font}");
    }
    if let Some(size) = style.size {
        let _ = write!(out, "\\fs{size}");
    }
    if style.bold {
        out.push_str("\\b1");
    }
    if style.italic {
        out.push_str("\\i1");
    }
    if style.underline {
        out.push_str("\\u1");
    }
    if let Some(sc) = &style.stroke_color {
        let _ = write!(out, "\\3c{}", to_ass_color(sc));
    }
    if let Some(sw) = style.stroke_width {
        let _ = write!(out, "\\bord{sw}");
    }
    if let Some(bg) = &style.bg_color {
        let _ = write!(out, "\\4c{}", to_ass_color(bg));
    }
}

fn push_active_overrides(out: &mut String, style: &ResolvedStyle) {
    if let Some(scale) = style.scale {
        let pct = (scale * 100.0).round() as u32;
        let _ = write!(out, "\\fscx{pct}\\fscy{pct}");
    }
}

fn push_animation(out: &mut String, animation: Option<Animation>, duration_ms: u32) {
    let anim = animation.unwrap_or(Animation::None);
    if matches!(anim, Animation::None) {
        return;
    }
    let half = duration_ms.clamp(200, 500) / 2;
    match anim {
        Animation::Pop => {
            // Scale up then settle: 0ms → 120%, half → 120%, full → 100%.
            let _ = write!(
                out,
                "\\fscx90\\fscy90\\t(0,{half},\\fscx120\\fscy120)\\t({half},{full},\\fscx100\\fscy100)",
                full = duration_ms.min(500),
            );
        }
        Animation::Fade => {
            let _ = write!(out, "\\alpha&HFF&\\t(0,{half},\\alpha&H00&)");
        }
        Animation::Slide => {
            // Tiny upward slide using org + t.
            let _ = write!(
                out,
                "\\t(0,{half},\\fscx100\\fscy100)\\move(0,30,0,0,0,{half})",
            );
        }
        Animation::None => {}
    }
}

// ===== style resolution =====

struct ResolvedStyle {
    color: Option<String>,
    font: Option<String>,
    size: Option<u32>,
    bold: bool,
    italic: bool,
    underline: bool,
    stroke_color: Option<String>,
    stroke_width: Option<u32>,
    bg_color: Option<String>,
    scale: Option<f64>,
}

fn resolve_style(
    defaults: &Defaults,
    chunk_override: Option<&StyleOverride>,
    word_override: Option<&WordStyle>,
) -> ResolvedStyle {
    let chunk = chunk_override;
    let word = word_override;
    ResolvedStyle {
        color: pick_color(
            &defaults.color,
            chunk.and_then(|c| c.color.as_deref()),
            word.and_then(|w| w.color.as_deref()),
        ),
        font: pick_font(
            &defaults.font,
            chunk.and_then(|c| c.font.as_deref()),
            word.and_then(|w| w.font.as_deref()),
        ),
        size: pick_u32(
            defaults.size,
            chunk.and_then(|c| c.size),
            word.and_then(|w| w.size),
        ),
        bold: word.and_then(|w| w.bold).unwrap_or(false),
        italic: word.and_then(|w| w.italic).unwrap_or(false),
        underline: word.and_then(|w| w.underline).unwrap_or(false),
        stroke_color: resolve_stroke_color(
            defaults.stroke.as_ref(),
            chunk.and_then(|c| c.stroke.as_ref()),
            word,
        ),
        stroke_width: resolve_stroke_width(
            defaults.stroke.as_ref(),
            chunk.and_then(|c| c.stroke.as_ref()),
            word,
        ),
        bg_color: word.and_then(|w| w.bg_color.clone()),
        scale: word.and_then(|w| w.scale),
    }
}

fn pick_color(default: &str, chunk: Option<&str>, word: Option<&str>) -> Option<String> {
    if let Some(w) = word {
        return Some(w.to_string());
    }
    if let Some(c) = chunk {
        return Some(c.to_string());
    }
    Some(default.to_string())
}

fn pick_font(default: &str, chunk: Option<&str>, word: Option<&str>) -> Option<String> {
    if let Some(w) = word {
        return Some(w.to_string());
    }
    if let Some(c) = chunk {
        return Some(c.to_string());
    }
    Some(default.to_string())
}

fn pick_u32(default: u32, chunk: Option<u32>, word: Option<u32>) -> Option<u32> {
    if let Some(w) = word {
        return Some(w);
    }
    if let Some(c) = chunk {
        return Some(c);
    }
    Some(default)
}

fn resolve_stroke_color(
    default: Option<&Stroke>,
    chunk: Option<&Stroke>,
    word: Option<&WordStyle>,
) -> Option<String> {
    if let Some(w) = word.and_then(|w| w.stroke_color.clone()) {
        return Some(w);
    }
    if let Some(c) = chunk {
        return Some(c.color.clone());
    }
    default.map(|d| d.color.clone())
}

fn resolve_stroke_width(
    default: Option<&Stroke>,
    chunk: Option<&Stroke>,
    word: Option<&WordStyle>,
) -> Option<u32> {
    if let Some(w) = word.and_then(|w| w.stroke_width) {
        return Some(w);
    }
    if let Some(c) = chunk {
        return Some(c.width);
    }
    default.map(|d| d.width)
}

fn position_override(position: &Position, canvas_h: u32) -> String {
    let _ = canvas_h;
    let mut out = String::new();
    if position.y_offset != 0 || position.x_offset != 0 {
        // `an2` keeps bottom-center alignment; pos numbers are rendered
        // relative to the Default style anchor, so we use \move sparingly.
        // For MVP we nudge via MarginV inside the event would require
        // regenerating margins per-event; instead rely on the default style
        // margin + per-chunk \move when explicit y_offset is set.
        if position.y_offset != 0 {
            let _ = write!(out, "{{\\shad0\\pos(540,{})}}", 1920 - position.y_offset);
        }
    }
    out
}

// ===== shadow helper (unused for now, keeps symbol exported) =====

#[allow(dead_code)]
fn shadow_depth(shadow: Option<&Shadow>) -> f64 {
    shadow.map_or(0.0, |s| s.depth)
}

// ===== utilities =====

fn format_ts(seconds: f64) -> String {
    let total_cs = (seconds * 100.0).round() as u64;
    let hours = total_cs / 360_000;
    let minutes = (total_cs / 6_000) % 60;
    let secs = (total_cs / 100) % 60;
    let cs = total_cs % 100;
    format!("{hours}:{minutes:02}:{secs:02}.{cs:02}")
}

fn to_ass_color(rgb: &str) -> String {
    let rgb = rgb.trim_start_matches('#');
    if rgb.len() < 6 {
        return "&HFFFFFF&".to_string();
    }
    let r = &rgb[0..2];
    let g = &rgb[2..4];
    let b = &rgb[4..6];
    format!("&H{b}{g}{r}&").to_ascii_uppercase()
}
