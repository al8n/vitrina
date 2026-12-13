//! The vitrina model and its emitters.
//!
//! The rule of this crate is: model in, tokens out, and nothing in it parses. The model is plain
//! values, with `syn` types only where Rust syntax must be carried; the emitters turn a model
//! into the impls of a type, or into the whole item. It is used by the attribute grammar, by the
//! derive and by code generators such as smear-codegen, which build the model directly. The
//! `debug` feature adds `prettyplease`, to print the emitted code.
#![forbid(unsafe_code)]
#![deny(missing_docs)]
