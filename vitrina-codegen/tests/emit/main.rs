//! The emitters' goldens: a model goes in, and the emitted text is compared with a checked-in file.
//!
//! Every golden is a file in `tests/goldens/`, the pretty-printed output of `emit_item()`: the item,
//! then its impls. The same file is `include!`d by `tests/compiled.rs` next to a test that calls the
//! methods, against the real runtime, so the text that is compared is the text that is compiled.
//! `VITRINA_BLESS=1 cargo test -p vitrina-codegen --test emit` rewrites the files.

mod allocators;
mod common;
mod ctors;
mod enums;
mod field_bounds;
mod getters;
mod items;
mod model_accessors;
mod options;
mod rules;
mod setters;
mod tables;
mod variants;
