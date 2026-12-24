# `vitrina-derive`

[![Crates.io](https://img.shields.io/crates/v/vitrina-derive.svg)](https://crates.io/crates/vitrina-derive)
[![Documentation](https://docs.rs/vitrina-derive/badge.svg)](https://docs.rs/vitrina-derive)
[![License](https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg)](https://github.com/al8n/vitrina)

The proc-macro entry points of [vitrina](https://github.com/al8n/vitrina).

This crate holds the entry points and nothing else: it parses the input with `syn`, hands the
`#[view(...)]` attributes to `vitrina-grammar`, asks `vitrina-codegen` to emit the code of the
model that comes back, and returns the tokens. A proc-macro crate cannot be linked by a library, so
the parser and the emitters live in crates of their own.

Use `#[derive(View)]` and `#[vitrina::variants]` through the `vitrina` crate, which re-exports them
with its default `derive` feature. The derive's documentation there covers every family and option,
and the surface it supports.
