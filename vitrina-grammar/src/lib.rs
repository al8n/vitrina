//! The `#[view(...)]` attribute grammar, and that of `#[vitrina::variants]`.
//!
//! This crate parses the words and value forms of the `#[view(...)]` attribute into a
//! `vitrina-codegen` model. Errors carry the span of the author's token. The parser lives apart
//! from the derive so other proc-macros can use it. The emitters live in `vitrina-codegen`, which
//! also accepts models built directly by code generators.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod conflict;
mod entry;
mod field;
mod item;
mod spans;
mod value;
mod variant;
mod variants;
mod words;

use proc_macro2::{Span, TokenStream};
use syn::{DeriveInput, Result};
use vitrina_codegen::{ItemModel, VariantStructs};

type ParsedWithSpans<F> = Result<(ItemModel, F)>;

/// Parses `#[view(...)]` attributes on `input` into a validated [`ItemModel`].
///
/// A bare `#[view]` is equivalent to `#[view()]`.
///
/// Validates all grammar rules, model inheritance and consistency rules, and method-name and
/// constructor-parameter collisions, attaching each refusal to the offending token's span. It
/// reads no `#[serde(...)]`, `#[arg(...)]` or `#[clap(...)]` attribute: a user who points one at
/// a generated default writes it, `#[serde(default = "Pool::default_port")]` or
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
/// variant discriminants, and non-`view` attributes on a variant's fields) is accepted for
/// `emit_impls` and is not re-emitted by `emit_item`.
///
/// # Errors
///
/// Returns a [`syn::Error`] pointing at the offending attribute, option, field, or variant.
pub fn parse(input: &DeriveInput) -> Result<ItemModel> {
  let mut spans = spans::SpanMap::new(input.ident.span());
  item::parse_input(input, &mut spans)
}

/// Parses an enum under `#[variants(args)]` into a checked [`VariantStructs`].
///
/// `args` is what stands between the parentheses of the attribute, and is empty for a bare one.
/// The options of a variant's own `#[variant(...)]` are read into the model, and the attribute is
/// taken away from the enum it holds.
///
/// # Errors
///
/// Returns a [`syn::Error`] pointing at the offending item, option, variant, attribute or
/// visibility.
pub fn parse_variants(args: TokenStream, item: TokenStream) -> Result<VariantStructs> {
  variants::parse(args, item)
}

/// Parses an item and retains literal spans for deferred derive diagnostics.
///
/// # Errors
///
/// Returns the same errors as [`parse`].
#[doc(hidden)]
pub fn parse_with_spans(
  input: &DeriveInput,
) -> ParsedWithSpans<impl Fn(usize, Option<usize>) -> Option<Span>> {
  let mut spans = spans::SpanMap::new(input.ident.span());
  let model = item::parse_input(input, &mut spans)?;
  let lookup = move |index, alias| spans.variant_spelling_span(index, alias);
  Ok((model, lookup))
}
