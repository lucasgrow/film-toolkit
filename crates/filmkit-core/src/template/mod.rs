//! Template expansion: substitutes `$slot.X` scalars and `$for_each` arrays.
//!
//! A template is a `project.json`-shaped JSON value whose terminal strings may
//! contain `$slot.<name>` placeholders, and whose objects may have the special
//! key `$for_each` for array expansion.

mod expand;
mod resolve;

#[cfg(test)]
mod tests;

pub use expand::expand_template;
pub use resolve::resolve_template;
