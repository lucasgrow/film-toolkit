//! Typed errors for `filmkit-ai`.

use thiserror::Error;

/// Errors emitted by AI integration clients.
#[derive(Debug, Error)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)] // Groq prefix is intentional for forward-compat with other providers.
pub enum Error {
    /// `GROQ_API_KEY` missing or rejected by the API.
    #[error("Groq auth failed (check GROQ_API_KEY)")]
    GroqAuthFailed,
    /// Groq returned HTTP 429.
    #[error("Groq rate limit")]
    GroqRateLimit,
    /// Groq returned a 5xx response.
    #[error("Groq server error: {0}")]
    GroqServerError(String),
    /// Network request timed out.
    #[error("Groq request timeout")]
    GroqTimeout,
    /// Non-auth, non-rate-limit HTTP error.
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    /// Local filesystem error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// Deserialising a Groq response failed.
    #[error("json parse error: {0}")]
    JsonParse(#[from] serde_json::Error),
}

impl Error {
    /// Stable error code (matches PRD Contract 6 for the Groq subset).
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Error::GroqAuthFailed => "groq_auth_failed",
            Error::GroqRateLimit => "groq_rate_limit",
            Error::GroqServerError(_) => "groq_server_error",
            Error::GroqTimeout => "groq_timeout",
            Error::Http(_) => "groq_server_error",
            Error::Io(_) => "io_error",
            Error::JsonParse(_) => "schema_invalid",
        }
    }
}

/// Result alias.
pub type Result<T> = std::result::Result<T, Error>;
