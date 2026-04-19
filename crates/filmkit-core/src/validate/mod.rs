//! Project validation: schema-level rules and path resolution.
//!
//! Validation runs in two phases:
//!
//! 1. [`project::validate_project`] — schema-only checks (schema_version,
//!    duration bounds, non-empty tracks, `out > in`). No filesystem access.
//! 2. [`paths::validate_and_resolve_paths`] — filesystem resolution of all
//!    asset paths relative to the project root; rejects paths outside the
//!    project root.

pub mod paths;
pub mod project;

#[cfg(test)]
mod tests;

pub use paths::{ResolvedProject, validate_and_resolve_paths};
pub use project::{SUPPORTED_SCHEMA_VERSION, validate_project};
