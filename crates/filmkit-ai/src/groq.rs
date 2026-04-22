//! Groq Whisper client.
//!
//! Thin wrapper around the OpenAI-compatible Groq transcriptions endpoint.
//! Emits a [`WordsFile`] (PRD Contract 2) from a local audio file.

use std::path::{Path, PathBuf};

use filmkit_core::schema::{Segment, Word, WordsFile};
use serde::Deserialize;

use super::errors::{Error, Result};

const ENDPOINT: &str = "https://api.groq.com/openai/v1/audio/transcriptions";

/// Groq transcription client.
pub struct GroqClient {
    api_key: String,
    client: reqwest::Client,
    endpoint: String,
}

impl std::fmt::Debug for GroqClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroqClient")
            .field("api_key", &"***REDACTED***")
            .field("endpoint", &self.endpoint)
            .finish()
    }
}

impl GroqClient {
    /// Build a client using the `GROQ_API_KEY` environment variable.
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("GROQ_API_KEY").map_err(|_| Error::GroqAuthFailed)?;
        Ok(Self::new(api_key))
    }

    /// Build a client with an explicit API key.
    #[must_use]
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: reqwest::Client::new(),
            endpoint: ENDPOINT.to_string(),
        }
    }

    /// Override the endpoint (used by tests).
    #[must_use]
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into();
        self
    }

    /// Transcribe the given audio file into a [`WordsFile`].
    pub async fn transcribe(
        &self,
        audio_path: &Path,
        language: Option<&str>,
        model: &str,
    ) -> Result<WordsFile> {
        let bytes = tokio::fs::read(audio_path).await?;
        let filename = audio_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "audio.wav".to_string());

        let part = reqwest::multipart::Part::bytes(bytes).file_name(filename);
        let mut form = reqwest::multipart::Form::new()
            .text("model", model.to_string())
            .text("response_format", "verbose_json")
            .text("timestamp_granularities[]", "word")
            .text("timestamp_granularities[]", "segment")
            .part("file", part);
        if let Some(lang) = language {
            form = form.text("language", lang.to_string());
        }

        let response = self
            .client
            .post(&self.endpoint)
            .bearer_auth(&self.api_key)
            .multipart(form)
            .send()
            .await?;

        match response.status().as_u16() {
            200 => {}
            401 | 403 => return Err(Error::GroqAuthFailed),
            429 => return Err(Error::GroqRateLimit),
            500..=599 => {
                let msg = response.text().await.unwrap_or_default();
                return Err(Error::GroqServerError(msg));
            }
            code => {
                let msg = response.text().await.unwrap_or_default();
                return Err(Error::GroqServerError(format!("unexpected {code}: {msg}")));
            }
        }

        let raw: RawResponse = response.json().await?;
        Ok(into_words_file(raw, audio_path.to_path_buf(), model))
    }
}

/// Minimal shape of the Groq verbose_json response we care about.
#[derive(Debug, Deserialize)]
struct RawResponse {
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    words: Vec<RawWord>,
    #[serde(default)]
    segments: Vec<RawSegment>,
}

#[derive(Debug, Deserialize)]
struct RawWord {
    word: String,
    start: f64,
    end: f64,
    #[serde(default)]
    confidence: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct RawSegment {
    id: Option<u64>,
    text: String,
    start: f64,
    end: f64,
}

fn into_words_file(raw: RawResponse, audio_path: PathBuf, model: &str) -> WordsFile {
    let mut words = Vec::with_capacity(raw.words.len());
    for (idx, w) in raw.words.iter().enumerate() {
        words.push(Word {
            idx,
            word: w.word.clone(),
            start: w.start,
            end: w.end,
            confidence: w.confidence.unwrap_or(0.0),
        });
    }

    let mut segments = Vec::with_capacity(raw.segments.len());
    for (idx, s) in raw.segments.iter().enumerate() {
        let start_word = words.iter().position(|w| w.start >= s.start).unwrap_or(0);
        let end_word = words
            .iter()
            .rposition(|w| w.end <= s.end + 0.01)
            .map(|i| i + 1)
            .unwrap_or(start_word);
        segments.push(Segment {
            idx: s.id.map_or(idx, |id| id as usize),
            text: s.text.clone(),
            start: s.start,
            end: s.end,
            word_range: [start_word, end_word],
        });
    }

    WordsFile {
        schema_version: "1.0".to_string(),
        language: raw.language.unwrap_or_else(|| "unknown".to_string()),
        audio_path,
        audio_duration_s: raw.duration.unwrap_or(0.0),
        model: model.to_string(),
        words,
        segments,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_impl_redacts_api_key() {
        let client = GroqClient::new("gsk_secret_xyz".to_string());
        let formatted = format!("{client:?}");
        assert!(formatted.contains("***REDACTED***"));
        assert!(!formatted.contains("gsk_secret_xyz"));
    }

    #[test]
    fn into_words_file_maps_words() {
        let raw = RawResponse {
            language: Some("pt".to_string()),
            duration: Some(5.0),
            words: vec![
                RawWord {
                    word: "Em".to_string(),
                    start: 0.0,
                    end: 0.12,
                    confidence: Some(0.95),
                },
                RawWord {
                    word: "1219".to_string(),
                    start: 0.12,
                    end: 0.85,
                    confidence: None,
                },
            ],
            segments: vec![RawSegment {
                id: Some(0),
                text: "Em 1219".to_string(),
                start: 0.0,
                end: 0.85,
            }],
        };
        let wf = into_words_file(raw, PathBuf::from("a.mp3"), "whisper-large-v3-turbo");
        assert_eq!(wf.language, "pt");
        assert_eq!(wf.words.len(), 2);
        assert_eq!(wf.words[0].idx, 0);
        assert_eq!(wf.words[1].confidence, 0.0);
        assert_eq!(wf.segments[0].word_range, [0, 2]);
    }
}
