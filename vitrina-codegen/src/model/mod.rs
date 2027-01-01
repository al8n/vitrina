//! The model: plain values that describe an item and the methods vitrina generates for it.
//!
//! Every model type keeps its parts private and has, for each part, what vitrina itself would
//! generate for it with every family on: the getter, `_mut`, `set_` and `with_`; the `optional`
//! families for an optional part; the default rows of the `seq` table for a list part. A model is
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
mod optional_collection;
mod seq;
mod set;
mod spec;
pub(crate) mod strings;
mod variant;
mod variants;
mod words;

pub use common::CommonOptions;
pub use ctor::{CtorArg, CtorModel, CtorRole, Init};
pub use default::{
  DefaultConstSpec, DefaultFnSpec, DefaultMode, DefaultModel, DefaultSource, DefaultSources,
  FieldDefault,
};
pub use field::{
  Families, FieldIdent, FieldModel, FieldShape, MapShape, OptionalShape, SeqShape, SetShape,
};
pub use generics::GeneratedParam;
pub(crate) use generics::{
  follows_apostrophe, follows_path_separator, is_bare_param, is_relaxed_param, mentions_generic,
  precedes_path_separator, relaxes_sized,
};
pub use item::{DebugOut, EnumModel, ItemModel, StructModel, StructShape, ViewImpl};
pub use map::{MapMethodSpec, MapTable};
pub use optional_collection::{
  OptionalCollection, OptionalMapMethodSpec, OptionalMapTable, OptionalSeqMethodSpec,
  OptionalSeqTable, OptionalSetMethodSpec, OptionalSetTable,
};
pub use seq::{SeqMethodSpec, SeqTable};
pub use set::{SetMethodSpec, SetTable};
pub use spec::{
  Callable, ClearSpec, Conversion, FnConversion, GetterSpec, IntoSpec, MaybeSetSpec, MaybeWithSpec,
  MutSpec, PinnedView, RefMutSpec, RefSpec, ReplaceSpec, SetIfSpec, SetterSpec, TakeSpec,
  ToggleSpec, TryIntoConversion, UpdateSpec, ViewSpec, WithIfSpec, WithSpec, WithoutSpec,
};
pub use strings::{AsStrSpec, FromStrMode, FromStrSpec, RenameRule};
pub use variant::{IsSpec, TryUnwrapSpec, UnwrapSpec, VariantFamilies, VariantModel, VariantShape};
pub use variants::{VariantStructSpec, VariantStructs};
pub use words::{
  Family, MapRow, OptionalMapRow, OptionalSeqRow, OptionalSetRow, SeqKey, SetRow, ShapeWord,
  VariantFamily,
};

#[cfg(test)]
mod tests;
