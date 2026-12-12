# `vitrina-grammar`

[![Crates.io](https://img.shields.io/crates/v/vitrina-grammar.svg)](https://crates.io/crates/vitrina-grammar)
[![Documentation](https://docs.rs/vitrina-grammar/badge.svg)](https://docs.rs/vitrina-grammar)
[![License](https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg)](https://github.com/al8n/vitrina)

The `#[vitrina(...)]` attribute grammar of [vitrina](https://github.com/al8n/vitrina).

This crate will hold the parser of every word, value form and refusal of the attribute: its output
is the model of `vitrina-codegen`, and its errors carry the span of the author's token. It is a
crate of its own, apart from the derive, because no library can link a proc-macro crate: a parser
inside the derive is a parser that no other proc-macro can reach. The emitters stay out of it, in
`vitrina-codegen`, which parses nothing.

For now the crate is a skeleton and exports nothing.
