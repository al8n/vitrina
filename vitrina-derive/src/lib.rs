//! The proc-macro entry point of vitrina.
//!
//! This crate holds the entry points and nothing else: it parses the input with `syn`, hands the
//! `#[vitrina(...)]` attributes to `vitrina-grammar`, asks `vitrina-codegen` to emit the code of
//! the model that comes back, and returns the tokens. A proc-macro crate cannot be linked by a
//! library, so the parser and the emitters live in crates of their own. Use the derive through
//! the `vitrina` crate, which re-exports it.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};
use vitrina_codegen::ItemModel;

/// Derives vitrina's accessors, constructors and enum helpers for a struct or an enum, as the
/// `#[vitrina(...)]` attributes on it ask.
///
/// The derive writes the impls and never the item. A refusal is a `compile_error!` at the
/// offending token.
///
/// Generated items may share a name under `cfg`s the user makes exclusive, `#[cfg(unix)]` and
/// `#[cfg(not(unix))]`: vitrina reasons about no configuration, and a real overlap is rustc's
/// duplicate-definition error in the configuration where both exist.
#[proc_macro_derive(Vitrina, attributes(vitrina))]
pub fn derive_vitrina(input: TokenStream) -> TokenStream {
  let input = parse_macro_input!(input as DeriveInput);
  match expand(&input) {
    Ok(tokens) => tokens.into(),
    Err(err) => err.to_compile_error().into(),
  }
}

/// Parses `input`'s `#[vitrina(...)]` attributes into a model and emits its impls. The grammar
/// spans its refusals; an emitter's refusal, which the grammar did not foresee, falls on the
/// item's name.
fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
  let model = vitrina_grammar::parse(input)?;
  let emitted = match &model {
    ItemModel::Struct(model) => model.emit_impls(),
    ItemModel::Enum(model) => model.emit_impls(),
  };
  emitted.map_err(|err| syn::Error::new(input.ident.span(), err))
}
