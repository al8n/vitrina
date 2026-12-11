//! The `#[vitrina(...)]` attribute grammar.
//!
//! This crate holds the hand-written parser for every word, value form, and refusal of the
//! `#[vitrina(...)]` attribute: its output is the model of `vitrina-codegen`, and its errors
//! carry the span of the author's token. It lives in a crate of its own, apart from the derive,
//! because no library can link a proc-macro crate: a parser inside the derive would be unreachable
//! to other proc-macros. The emitters stay out of it, in `vitrina-codegen`, which parses nothing.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod check;
mod conflict;
mod entry;
mod field;
mod item;
mod spans;
mod value;
mod variant;
mod words;

use syn::{DeriveInput, Result};
use vitrina_codegen::ItemModel;

/// Parses `#[vitrina(...)]` attributes on `input` into a validated [`ItemModel`].
///
/// Validates all grammar rules, model inheritance and consistency rules, method-name and
/// constructor-parameter collisions, and `check(serde, clap)` constraints when requested,
/// attaching each refusal to the offending token's span.
///
/// This parser is designed for derive-style (`emit_impls`) expansion where the original item
/// definition remains in source. Rust syntax that `vitrina-codegen`'s model does not carry
/// (field visibilities, explicit enum variant discriminants, and non-`vitrina` attributes on a
/// newtype variant's payload field) is accepted for `emit_impls` and is not re-emitted by
/// `emit_item`.
///
/// # Errors
///
/// Returns a [`syn::Error`] pointing at the offending attribute, option, field, or variant.
pub fn parse(input: &DeriveInput) -> Result<ItemModel> {
  item::parse_input(input)
}
