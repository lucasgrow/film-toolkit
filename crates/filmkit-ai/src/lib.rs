//! AI integrations (Groq Whisper) for filmkit.

#![deny(missing_docs)]

pub mod errors;
pub mod groq;

pub use errors::{Error, Result};
pub use groq::GroqClient;
