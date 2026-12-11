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

/// Derives vitrina's accessors, constructors and enum helpers for a struct or an enum, as the
/// `#[vitrina(...)]` attributes on it ask. For now it generates nothing.
///
/// Generated items may share a name under `cfg`s the user makes exclusive, `#[cfg(unix)]` and
/// `#[cfg(not(unix))]`: vitrina reasons about no configuration, and a real overlap is rustc's
/// duplicate-definition error in the configuration where both exist. A `serde` or `clap` default
/// that names a helper vitrina generates for another field is refused.
#[proc_macro_derive(Vitrina, attributes(vitrina))]
pub fn derive_vitrina(_input: TokenStream) -> TokenStream {
  TokenStream::new()
}
