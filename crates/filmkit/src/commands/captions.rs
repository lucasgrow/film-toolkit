//! `filmkit captions init / apply-highlights / render` — the granular
//! captions pipeline.

use std::path::{Path, PathBuf};

use anyhow::Context;
use filmkit_core::kinetic::{
    Animation, CaptionsScript, HighlightsFile, WordStyle, init_script, load_preset,
    load_preset_file, render_script,
};
use filmkit_core::schema::WordsFile;

use crate::cli::CaptionsOp;

use super::markdown_extract;

/// Dispatch a `captions` sub-operation.
pub fn run(op: CaptionsOp) -> anyhow::Result<()> {
    match op {
        CaptionsOp::Init {
            words,
            style,
            style_file,
            width,
            height,
            out,
        } => run_init(&words, &style, style_file.as_deref(), width, height, &out),
        CaptionsOp::ApplyHighlights {
            captions,
            highlights,
            from_markdown,
        } => run_apply(&captions, highlights.as_deref(), from_markdown.as_deref()),
        CaptionsOp::Render { captions, out } => run_render(&captions, &out),
    }
}

fn run_init(
    words_path: &Path,
    style: &str,
    style_file: Option<&Path>,
    width: u32,
    height: u32,
    out: &Path,
) -> anyhow::Result<()> {
    let preset = match style_file {
        Some(p) => load_preset_file(p).context("load preset file")?,
        None => load_preset(style).context("load built-in preset")?,
    };
    let words_src = std::fs::read_to_string(words_path)
        .with_context(|| format!("read {}", words_path.display()))?;
    let words: WordsFile = serde_json::from_str(&words_src).context("parse words.json")?;
    let script = init_script(&words, &preset, width, height);
    write_script(out, &script)
}

fn run_apply(
    captions_path: &Path,
    highlights_path: Option<&Path>,
    markdown_path: Option<&Path>,
) -> anyhow::Result<()> {
    let mut script = load_script(captions_path)?;
    let highlights = if let Some(md) = markdown_path {
        let md_src =
            std::fs::read_to_string(md).with_context(|| format!("read {}", md.display()))?;
        markdown_extract::extract_highlights(&md_src)
    } else {
        let path = highlights_path
            .context("pass either a highlights.json argument or --from-markdown SCRIPT.md")?;
        let src =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        serde_json::from_str::<HighlightsFile>(&src).context("parse highlights.json")?
    };
    apply_highlights_in_place(&mut script, &highlights);
    write_script(captions_path, &script)
}

fn run_render(captions_path: &Path, out: &Path) -> anyhow::Result<()> {
    let script = load_script(captions_path)?;
    let ass = render_script(&script);
    std::fs::write(out, ass).with_context(|| format!("write {}", out.display()))?;
    Ok(())
}

fn load_script(path: &Path) -> anyhow::Result<CaptionsScript> {
    let src =
        std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    serde_json::from_str(&src).context("parse captions.json")
}

fn write_script(path: &Path, script: &CaptionsScript) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(script).context("serialize captions")?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("create {}", parent.display()))?;
        }
    }
    std::fs::write(path, json).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

fn apply_highlights_in_place(script: &mut CaptionsScript, highlights: &HighlightsFile) {
    // Build a lookup from normalised word → color hex. The `HighlightsFile`
    // schema already stores colours by named swatch (`yellow`, `red`, …);
    // for MVP we only support the three most common named colours, each
    // mapping to a canonical hex.
    let palette: std::collections::HashMap<&str, &str> = [
        ("yellow", "#FFD700"),
        ("red", "#FF4444"),
        ("cyan", "#00FFFF"),
        ("green", "#00FF00"),
        ("pink", "#FF69B4"),
    ]
    .into_iter()
    .collect();

    for (color_name, words) in &highlights.highlights {
        let Some(&hex) = palette.get(color_name.as_str()) else {
            continue;
        };
        let normalised: std::collections::HashSet<String> =
            words.iter().map(|w| normalise_word(w)).collect();
        for chunk in script.chunks.iter_mut() {
            for word in chunk.words.iter_mut() {
                if normalised.contains(&normalise_word(&word.word)) {
                    merge_word_style(
                        word,
                        WordStyle {
                            color: Some(hex.to_string()),
                            animation: Some(Animation::Pop),
                            scale: Some(1.15),
                            ..WordStyle::default()
                        },
                    );
                }
            }
        }
    }
}

fn merge_word_style(word: &mut filmkit_core::kinetic::ScriptWord, overlay: WordStyle) {
    let existing = word.style.clone().unwrap_or_default();
    word.style = Some(WordStyle {
        color: overlay.color.or(existing.color),
        font: overlay.font.or(existing.font),
        size: overlay.size.or(existing.size),
        scale: overlay.scale.or(existing.scale),
        bold: overlay.bold.or(existing.bold),
        italic: overlay.italic.or(existing.italic),
        underline: overlay.underline.or(existing.underline),
        stroke_color: overlay.stroke_color.or(existing.stroke_color),
        stroke_width: overlay.stroke_width.or(existing.stroke_width),
        bg_color: overlay.bg_color.or(existing.bg_color),
        animation: overlay.animation.or(existing.animation),
    });
}

fn normalise_word(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

// Silence unused warning when `PathBuf` isn't referenced in the crate.
#[allow(dead_code)]
fn _type_stub() -> PathBuf {
    PathBuf::new()
}
