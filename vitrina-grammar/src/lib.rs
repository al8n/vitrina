//! The `#[vitrina(...)]` attribute grammar.
//!
//! This crate holds the hand-written parser for every word, value form, and refusal of the
//! `#[vitrina(...)]` attribute: its output is the model of `vitrina-codegen`, and its errors
//! carry the span of the author's token. It lives in a crate of its own, apart from the derive,
//! because no library can link a proc-macro crate: a parser inside the derive would be unreachable
//! to other proc-macros. The emitters stay out of it, in `vitrina-codegen`, which parses nothing.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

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
/// Validates all grammar rules, model inheritance and consistency rules, and method-name and
/// constructor-parameter collisions, attaching each refusal to the offending token's span. It
/// reads no `#[serde(...)]`, `#[arg(...)]` or `#[clap(...)]` attribute: a user who points one at
/// a generated default writes it, `#[serde(default = "Self::default_port")]` or
/// `#[arg(default_value_t = Self::DEFAULT_PORT)]`, and rustc reports a reference that does not
/// resolve.
///
/// The parser reasons about no configuration. Generated items may share a name under `cfg`s the
/// user makes exclusive, and a real overlap is rustc's duplicate-definition error in the
/// configuration where both exist; a pair under the same `cfg` text, or with one of the two under
/// none, is refused here.
///
/// This parser targets derive-style (`emit_impls`) expansion where the original item definition
/// remains in source. Because `rustc` removes disabled fields and variants and expands
/// `#[cfg_attr(...)]` before invoking a derive macro while leaving enabled `#[cfg(...)]`
/// attributes attached to surviving fields and variants, `parse` drops top-level `#[cfg(...)]`
/// attributes on fields and variants (they are true by construction in derive input). Whole-item
/// generators building [`vitrina_codegen::StructModel`] directly still trigger
/// `Rule::CfgOnTupleField` for `#[cfg]` on a tuple field.
///
/// Rust syntax that `vitrina-codegen`'s model does not carry (field visibilities, explicit enum
/// variant discriminants, and non-`vitrina` attributes on a newtype variant's payload field) is
/// accepted for `emit_impls` and is not re-emitted by `emit_item`.
///
/// # Errors
///
/// Returns a [`syn::Error`] pointing at the offending attribute, option, field, or variant.
pub fn parse(input: &DeriveInput) -> Result<ItemModel> {
  item::parse_input(input)
}
