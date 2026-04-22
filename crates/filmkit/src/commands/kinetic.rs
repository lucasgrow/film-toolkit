//! `filmkit kinetic` — build an ASS caption file.

use anyhow::Context;
use filmkit_ai::GroqClient;
use filmkit_core::kinetic::{
    HighlightsFile, KineticPreset, build_ass, load_preset, load_preset_file,
};
use filmkit_core::schema::WordsFile;

use crate::cli::KineticArgs;

use super::markdown_extract;

/// Execute `filmkit kinetic`.
pub async fn run(args: KineticArgs) -> anyhow::Result<()> {
    let preset = load_preset_choice(&args)?;

    let (words, highlights) = if let Some(md_path) = args.from_markdown.as_ref() {
        let audio = args
            .audio
            .as_ref()
            .with_context(|| "--from-markdown requires --audio AUDIO to drive transcription")?;
        let md = std::fs::read_to_string(md_path)
            .with_context(|| format!("read {}", md_path.display()))?;
        let highlights = markdown_extract::extract_highlights(&md);
        let client = GroqClient::from_env().context("Groq client init")?;
        let words = client
            .transcribe(audio, None, "whisper-large-v3-turbo")
            .await
            .context("transcribe audio")?;
        (words, highlights)
    } else {
        let words_path = args
            .words
            .as_ref()
            .context("words.json argument is required (unless using --from-markdown)")?;
        let highlights_path = args
            .highlights
            .as_ref()
            .context("highlights.json argument is required (unless using --from-markdown)")?;
        let words: WordsFile = serde_json::from_str(
            &std::fs::read_to_string(words_path)
                .with_context(|| format!("read {}", words_path.display()))?,
        )
        .context("parse words.json")?;
        let highlights: HighlightsFile = serde_json::from_str(
            &std::fs::read_to_string(highlights_path)
                .with_context(|| format!("read {}", highlights_path.display()))?,
        )
        .context("parse highlights.json")?;
        (words, highlights)
    };

    let ass = build_ass(&words.words, &highlights, &preset, 1080, 1920);
    std::fs::write(&args.out, ass).with_context(|| format!("write {}", args.out.display()))?;
    Ok(())
}

fn load_preset_choice(args: &KineticArgs) -> anyhow::Result<KineticPreset> {
    if let Some(path) = args.style_file.as_ref() {
        Ok(load_preset_file(path).context("load preset file")?)
    } else {
        Ok(load_preset(&args.style).context("load built-in preset")?)
    }
}
