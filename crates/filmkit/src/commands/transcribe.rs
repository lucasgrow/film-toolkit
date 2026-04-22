//! `filmkit transcribe` — Groq Whisper → `words.json`.

use anyhow::Context;
use filmkit_ai::GroqClient;

use crate::cli::TranscribeArgs;

/// Execute `filmkit transcribe`.
pub async fn run(args: TranscribeArgs) -> anyhow::Result<()> {
    let client = GroqClient::from_env().context("Groq client init")?;
    let words = client
        .transcribe(&args.audio, args.language.as_deref(), &args.model)
        .await
        .context("transcribe audio")?;

    if let Some(parent) = args.out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("create {}", parent.display()))?;
        }
    }
    let json = serde_json::to_string_pretty(&words).context("serialize words")?;
    std::fs::write(&args.out, json).with_context(|| format!("write {}", args.out.display()))?;
    Ok(())
}
