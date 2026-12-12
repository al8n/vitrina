//! The vitrina model and its emitters.
//!
//! The rule of this crate is: model in, tokens out, and nothing in it parses. The model is plain
//! values, with `syn` types only where Rust syntax must be carried; the emitters turn a model
//! into the impls of a type, or into the whole item. It is used by the attribute grammar, by the
//! derive and by code generators such as smear-codegen, which build the model directly. The
//! `debug` feature adds `prettyplease`, to print the emitted code.
//!
//! A model is built before inheritance: an item holds its type-level entries beside its fields'
//! or variants' own, and [`StructModel::merge_field`] and [`EnumModel::merge_variant`] merge
//! them. A rule that a model breaks is a [`ModelError`], which names the [`Rule`] and the
//! [`Site`], and carries no span.
//!
//! # Emitting
//!
//! There are two modes, on [`StructModel`] and on [`EnumModel`]. `emit_impls` writes the impls of
//! the item and nothing else, which is all a derive can do, since a derive cannot re-emit the item.
//! `emit_item` writes the item first, with its docs, derives and attributes and each field or
//! variant with its own, and then the same impls: the mode of a code generator that writes the
//! type itself. Both check the model against every rule first.
//!
//! Generated code never uses method-call syntax on the runtime and never a relative path, so
//! nothing in the user's scope can change what it means: every runtime name goes through the
//! model's crate path, and every other one is absolute. A field's getters are `const fn`s through
//! the runtime's viewers where the model asks for `const`, and none carries a clause on the
//! field's type except the runtime path of a field whose type names a parameter of the item, a
//! lifetime included.
//!
//! Two limits belong to the language. A getter that takes a reference is refused by rustc on a
//! `#[repr(packed)]` struct (E0793), so such a struct takes `by = copy`; and `into_x` moves out of
//! `self`, which a type with a `Drop` impl refuses (E0509).
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod emit;
mod error;
mod model;

pub use error::{
  EntrySite, FieldSite, ModelError, NameCollision, Rule, Site, StringCollision, Target, VariantSite,
};
pub use model::{
  AsStrSpec, ClearSpec, CommonOptions, Conversion, CtorArg, CtorModel, CtorRole, DebugOut,
  DefaultConstSpec, DefaultFnSpec, DefaultMode, DefaultModel, DefaultSource, DefaultSources,
  EnumModel, Families, Family, FieldDefault, FieldIdent, FieldModel, FieldShape, FnConversion,
  FromStrMode, FromStrSpec, GeneratedParam, GetterSpec, Init, IntoSpec, IsSpec, ItemModel,
  MaybeSetSpec, MaybeWithSpec, MutSpec, OptionShape, PinnedView, RefMutSpec, RefSpec, RenameRule,
  SetIfSpec, SetterSpec, ShapeWord, StructModel, StructShape, TakeSpec, ToggleSpec,
  TryIntoConversion, TryUnwrapSpec, UnwrapSpec, UpdateSpec, VariantFamilies, VariantFamily,
  VariantModel, VariantShape, VecKey, VecMethodSpec, VecShape, VecTable, ViewImpl, ViewSpec,
  WithIfSpec, WithSpec, WithoutSpec,
};
