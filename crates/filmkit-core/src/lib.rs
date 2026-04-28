//! Core schema, IR, and compilation logic for filmkit.
//!
//! This crate is the library consumed by the `filmkit` binary and any other
//! tool that needs to parse, validate, or transform `project.json` files.

#![deny(missing_docs)]

pub mod edit;
pub mod errors;
pub mod ir;
pub mod kinetic;
pub mod schema;
pub mod template;
pub mod validate;
