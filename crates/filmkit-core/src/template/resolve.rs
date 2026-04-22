//! Resolve a template name to a JSON document.
//!
//! Lookup order (first match wins):
//!
//! 1. `FILMKIT_TEMPLATES_DIR/<name>.json`
//! 2. `./templates/<name>.json` (relative to CWD)
//! 3. `~/.config/filmkit/templates/<name>.json`
//! 4. Built-in templates embedded at compile time.

use std::path::{Path, PathBuf};

use crate::errors::{Error, Result};

const LFC_SHORT: &str = include_str!("../../../../templates/lfc-short.json");

/// Resolve a template name to its JSON source text.
pub fn resolve_template(name: &str) -> Result<String> {
    if let Some(dir) = std::env::var_os("FILMKIT_TEMPLATES_DIR") {
        let candidate = Path::new(&dir).join(format!("{name}.json"));
        if candidate.exists() {
            return std::fs::read_to_string(&candidate).map_err(Error::from);
        }
    }

    let local = Path::new("templates").join(format!("{name}.json"));
    if local.exists() {
        return std::fs::read_to_string(&local).map_err(Error::from);
    }

    if let Some(home) = dirs::config_dir() {
        let candidate: PathBuf = home.join("filmkit/templates").join(format!("{name}.json"));
        if candidate.exists() {
            return std::fs::read_to_string(&candidate).map_err(Error::from);
        }
    }

    match name {
        "lfc-short" => Ok(LFC_SHORT.to_string()),
        other => Err(Error::SchemaInvalid(format!(
            "template '{other}' not found"
        ))),
    }
}
