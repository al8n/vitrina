# `vitrina-derive`

[![Crates.io](https://img.shields.io/crates/v/vitrina-derive.svg)](https://crates.io/crates/vitrina-derive)
[![Documentation](https://docs.rs/vitrina-derive/badge.svg)](https://docs.rs/vitrina-derive)
[![License](https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg)](https://github.com/al8n/vitrina)

The `#[derive(Vitrina)]` proc-macro entry point of [vitrina](https://github.com/al8n/vitrina).

This crate holds the entry points and nothing else: it parses the input with `syn`, hands the
`#[vitrina(...)]` attributes to `vitrina-grammar`, asks `vitrina-codegen` to emit the code of the
model that comes back, and returns the tokens. A proc-macro crate cannot be linked by a library, so
the parser and the emitters live in crates of their own.

Use the derive through the `vitrina` crate, which re-exports it with its default `derive` feature.
For now the derive accepts the `#[vitrina(...)]` helper attribute and generates nothing.
