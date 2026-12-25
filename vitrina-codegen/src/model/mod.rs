//! The model: plain values that describe an item and the methods vitrina generates for it.
//!
//! Every model type keeps its parts private and has, for each part, what vitrina itself would
//! generate for it with every family on: the getter, `_mut`, `set_` and `with_`; the `option`
//! families for an optional part; the default rows of the `vec` table for a list part. A model is
//! built before inheritance, and [`StructModel::merge_field`] and [`EnumModel::merge_variant`]
//! merge the type-level entries in.

#[macro_use]
mod accessors;

mod common;
mod ctor;
mod default;
mod field;
mod generics;
mod item;
mod map;
pub(crate) mod merge;
mod option_collection;
mod set;
mod spec;
pub(crate) mod strings;
mod variant;
mod variants;
mod vec;
mod words;

pub use common::CommonOptions;
pub use ctor::{CtorArg, CtorModel, CtorRole, Init};
pub use default::{
  DefaultConstSpec, DefaultFnSpec, DefaultMode, DefaultModel, DefaultSource, DefaultSources,
  FieldDefault,
};
pub use field::{
  Families, FieldIdent, FieldModel, FieldShape, MapShape, OptionShape, SetShape, VecShape,
};
pub use generics::GeneratedParam;
pub(crate) use generics::{
  follows_apostrophe, follows_path_separator, is_bare_param, is_relaxed_param, mentions_generic,
  precedes_path_separator, relaxes_sized,
};
pub use item::{DebugOut, EnumModel, ItemModel, StructModel, StructShape, ViewImpl};
pub use map::{MapMethodSpec, MapTable};
pub use option_collection::{
  OptionCollection, OptionMapMethodSpec, OptionMapTable, OptionSetMethodSpec, OptionSetTable,
  OptionVecMethodSpec, OptionVecTable,
};
pub use set::{SetMethodSpec, SetTable};
pub use spec::{
  ClearSpec, Conversion, FnConversion, GetterSpec, IntoSpec, MaybeSetSpec, MaybeWithSpec, MutSpec,
  PinnedView, RefMutSpec, RefSpec, ReplaceSpec, SetIfSpec, SetterSpec, TakeSpec, ToggleSpec,
  TryIntoConversion, UpdateSpec, ViewSpec, WithIfSpec, WithSpec, WithoutSpec,
};
pub use strings::{AsStrSpec, FromStrMode, FromStrSpec, RenameRule};
pub use variant::{IsSpec, TryUnwrapSpec, UnwrapSpec, VariantFamilies, VariantModel, VariantShape};
pub use variants::{VariantStructSpec, VariantStructs};
pub use vec::{VecMethodSpec, VecTable};
pub use words::{
  Family, MapRow, OptionMapRow, OptionSetRow, OptionVecRow, SetRow, ShapeWord, VariantFamily,
  VecKey,
};

#[cfg(test)]
mod tests;
