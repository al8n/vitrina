//! The `#[vitrina(...)]` attribute grammar.
//!
//! This crate will hold the parser of every word, value form and refusal of the attribute: its
//! output is the model of `vitrina-codegen`, and its errors carry the span of the author's token.
//! It is a crate of its own, apart from the derive, because no library can link a proc-macro
//! crate: a parser inside the derive is a parser that no other proc-macro can reach. The
//! emitters stay out of it, in `vitrina-codegen`, which parses nothing.
#![forbid(unsafe_code)]
#![deny(missing_docs)]
