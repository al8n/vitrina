# `vitrina-codegen`

[![Crates.io](https://img.shields.io/crates/v/vitrina-codegen.svg)](https://crates.io/crates/vitrina-codegen)
[![Documentation](https://docs.rs/vitrina-codegen/badge.svg)](https://docs.rs/vitrina-codegen)
[![License](https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg)](https://github.com/al8n/vitrina)

The model and the emitters of [vitrina](https://github.com/al8n/vitrina): a model goes in, tokens
come out, and nothing in this crate parses.

The model is plain values, with `syn` types only where Rust syntax must be carried. The emitters
turn a model into the impls of a type, or into the whole item. The attribute grammar, the derive and
code generators such as smear-codegen, which build the model directly, all use it.

For now the crate holds the model, its merge of type-level entries into fields and variants, and
the rules a model can break; the emitters come next.

## Feature flags

| Feature | Description | Default |
|---------|-------------|---------|
| `debug` | Pretty-prints the emitted code with `prettyplease`, for expansion snapshots and for generators that write the output to files | |
