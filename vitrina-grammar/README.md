# `vitrina-grammar`

[![Crates.io](https://img.shields.io/crates/v/vitrina-grammar.svg)](https://crates.io/crates/vitrina-grammar)
[![Documentation](https://docs.rs/vitrina-grammar/badge.svg)](https://docs.rs/vitrina-grammar)
[![License](https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg)](https://github.com/al8n/vitrina)

The `#[view(...)]` and `#[variants(...)]` attribute grammar of [vitrina](https://github.com/al8n/vitrina).

This crate parses every word, value form and refusal of the attributes. It returns the models of
`vitrina-codegen`, and its errors carry the span of the author's token. The derive and other
proc-macros can use this parser. Code generators can build the model directly and pass it to the
emitters in `vitrina-codegen`.
