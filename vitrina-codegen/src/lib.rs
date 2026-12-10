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
  DefaultConstSpec, DefaultFnSpec, DefaultMode, DefaultModel, DefaultSource, EnumModel, Families,
  Family, FieldDefault, FieldIdent, FieldModel, FieldShape, FnConversion, FromStrMode, FromStrSpec,
  GeneratedParam, GetterSpec, Init, IntoSpec, IsSpec, ItemModel, MaybeSetSpec, MaybeWithSpec,
  MutSpec, OptionShape, OptionsSpec, PinnedView, RefMutSpec, RefSpec, RenameRule, SetIfSpec,
  SetterSpec, ShapeWord, StructModel, StructShape, TakeSpec, ToggleSpec, TryIntoConversion,
  TryUnwrapSpec, UnwrapSpec, UpdateSpec, VariantFamilies, VariantFamily, VariantModel, VecKey,
  VecMethodSpec, VecShape, VecTable, ViewImpl, ViewSpec, WithIfSpec, WithSpec, WithoutSpec,
};
