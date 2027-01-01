//! The item models: a struct or an enum, with its type-level parts.

use std::path::PathBuf;

use proc_macro2::{Ident, Span};
use syn::{Attribute, Generics, Path, PathSegment, Visibility, punctuated::Punctuated};

use super::{
  AsStrSpec, CtorModel, DefaultModel, Families, FieldModel, FromStrSpec, RenameRule,
  VariantFamilies, VariantModel,
};
use crate::ModelError;

/// An item vitrina generates for: a struct or an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemModel {
  /// A struct.
  Struct(StructModel),
  /// An enum.
  Enum(EnumModel),
}

impl ItemModel {
  /// Checks the item against every rule the model can see; see [`StructModel::check`] and
  /// [`EnumModel::check`].
  ///
  /// # Errors
  ///
  /// The first rule the item breaks.
  pub fn check(&self) -> Result<(), ModelError> {
    match self {
      Self::Struct(model) => model.check(),
      Self::Enum(model) => model.check(),
    }
  }
}

/// A struct: what the whole item writes, its fields, and the type-level parts.
///
/// The model is built before inheritance. [`defaults`](StructModel::defaults) holds the
/// type-level entries, and [`merge_field`](StructModel::merge_field) merges them into a field, so
/// that a grammar and a code generator share one merge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructModel {
  ident: Ident,
  generics: Generics,
  vis: Visibility,
  method_vis: Option<Visibility>,
  crate_path: Path,
  item_attrs: Vec<Attribute>,
  derives: Vec<Path>,
  docs: Vec<String>,
  shape: StructShape,
  fields: Vec<FieldModel>,
  defaults: Families,
  ctors: Vec<CtorModel>,
  default: Option<DefaultModel>,
  view_impl: ViewImpl,
  debug: Option<DebugOut>,
}

impl StructModel {
  /// Creates the private struct `ident` of the shape `shape`, with no generics and no field,
  /// whose generated code reaches the runtime through `::vitrina`.
  pub fn new(ident: Ident, shape: StructShape) -> Self {
    Self {
      ident,
      generics: Generics::default(),
      vis: Visibility::Inherited,
      method_vis: None,
      crate_path: default_crate_path(),
      item_attrs: Vec::new(),
      derives: Vec::new(),
      docs: Vec::new(),
      shape,
      fields: Vec::new(),
      defaults: Families::new(),
      ctors: Vec::new(),
      default: None,
      view_impl: ViewImpl::ByRef,
      debug: None,
    }
  }

  accessors! {
    ref ident: Ident, "the struct's name" => ident_mut, set_ident, with_ident;

    /// Every impl carries them, with their where-clause.
    ref generics: Generics, "the struct's generics" => generics_mut, set_generics, with_generics;

    /// It is the default visibility of every generated method unless `method_vis` overrides it.
    ref vis: Visibility, "the struct's visibility" => vis_mut, set_vis, with_vis;

    /// The type-level bare `vis = …`: the default visibility for every generated method of the
    /// struct, unless a field or entry sets its own `vis`.
    option method_vis: Visibility, "the default visibility of the struct's generated methods" =>
      method_vis_mut, set_method_vis, with_method_vis,
      maybe_set_method_vis, maybe_with_method_vis, clear_method_vis, without_method_vis,
      take_method_vis;

    /// `crate = …`: generated code reaches the runtime through it, `::vitrina` by default.
    ref crate_path: Path, "the path of the vitrina runtime" =>
      crate_path_mut, set_crate_path, with_crate_path;

    /// The whole item writes them on the struct, apart from its derives and its docs.
    list item_attrs: Attribute, "the struct's attributes" =>
      item_attrs_mut, set_item_attrs, with_item_attrs,
      push_item_attr, with_item_attr, item_attrs_extend, insert_item_attr, remove_item_attr,
      pop_item_attr, item_attrs_retain, item_attrs_truncate, take_item_attrs;

    /// The whole item writes them in one `#[derive(...)]`.
    list derives: Path, "the struct's derives" =>
      derives_mut, set_derives, with_derives,
      push_derive, with_derive, derives_extend, insert_derive, remove_derive, pop_derive,
      derives_retain, derives_truncate, take_derives;

    /// One string per line, as `///` gives them.
    list docs: String, "the struct's documentation" =>
      docs_mut, set_docs, with_docs,
      push_doc, with_doc, docs_extend, insert_doc, remove_doc, pop_doc,
      docs_retain, docs_truncate, take_docs;

    copy shape: StructShape, "the struct's shape" => shape_mut, set_shape, with_shape;

    /// In declaration order.
    list fields: FieldModel, "the struct's fields" =>
      fields_mut, set_fields, with_fields,
      push_field, with_field, fields_extend, insert_field, remove_field, pop_field,
      fields_retain, fields_truncate, take_fields;

    /// The type-level entries, which every field inherits: `get` is on, every other family is
    /// off until an entry or a field's shape word switches it on, and `skip(...)` switches
    /// families off.
    ref defaults: Families, "the type-level entries" =>
      defaults_mut, set_defaults, with_defaults;

    /// `new(...)`, `try_new(...)` and the named ones.
    list ctors: CtorModel, "the struct's constructors" =>
      ctors_mut, set_ctors, with_ctors,
      push_ctor, with_ctor, ctors_extend, insert_ctor, remove_ctor, pop_ctor,
      ctors_retain, ctors_truncate, take_ctors;

    /// `default`: `None` generates no `impl Default`.
    option default: DefaultModel, "the struct's `impl Default`" =>
      default_mut, set_default, with_default,
      maybe_set_default, maybe_with_default, clear_default, without_default, take_default;

    copy view_impl: ViewImpl, "the view impls of the struct itself" =>
      view_impl_mut, set_view_impl, with_view_impl;

    /// `debug = stdout | stderr | "path"`: where the expansion is printed.
    option debug: DebugOut, "where the expansion is printed" =>
      debug_mut, set_debug, with_debug,
      maybe_set_debug, maybe_with_debug, clear_debug, without_debug, take_debug;
  }
}

/// The shape of a struct.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StructShape {
  /// `struct S { a: A }`.
  Named,
  /// `struct S(A, B);`. The only field of a newtype is named `inner`; with several, each field
  /// that generates anything needs a `rename`.
  Tuple,
  /// `struct S;`, which takes only `new`, `default` and `vis`.
  Unit,
}

/// The impls of vitrina's view traits for the type itself, so that a field of this type has a
/// view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ViewImpl {
  /// The view is `&Self`, through `RefViewer<Self>`.
  #[default]
  ByRef,
  /// `view = copy`: the view is a copy, through `CopyViewer<Self>`; the type must be `Copy`.
  ByCopy,
  /// `view = none`: no impl, for a type whose impls are written by hand.
  None,
}

/// Where `debug = …` prints the expansion.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DebugOut {
  /// `debug = stdout`.
  Stdout,
  /// `debug = stderr`.
  Stderr,
  /// `debug = "path"`: the file at the path.
  Path(PathBuf),
}

/// An enum: what the whole item writes, its variants, and the type-level parts.
///
/// [`defaults`](EnumModel::defaults) holds the type-level entries of the variant families, and
/// [`merge_variant`](EnumModel::merge_variant) merges them into a variant. The string forms
/// apply to an enum whose variants are all unit variants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumModel {
  ident: Ident,
  generics: Generics,
  vis: Visibility,
  method_vis: Option<Visibility>,
  crate_path: Path,
  item_attrs: Vec<Attribute>,
  derives: Vec<Path>,
  docs: Vec<String>,
  variants: Vec<VariantModel>,
  defaults: VariantFamilies,
  as_str: Option<AsStrSpec>,
  display: bool,
  parse: Option<FromStrSpec>,
  rename_all: Option<RenameRule>,
  view_impl: ViewImpl,
  debug: Option<DebugOut>,
}

impl EnumModel {
  /// Creates the private enum `ident`, with no generics and no variant, whose generated code
  /// reaches the runtime through `::vitrina`.
  pub fn new(ident: Ident) -> Self {
    Self {
      ident,
      generics: Generics::default(),
      vis: Visibility::Inherited,
      method_vis: None,
      crate_path: default_crate_path(),
      item_attrs: Vec::new(),
      derives: Vec::new(),
      docs: Vec::new(),
      variants: Vec::new(),
      defaults: VariantFamilies::new(),
      as_str: None,
      display: false,
      parse: None,
      rename_all: None,
      view_impl: ViewImpl::ByRef,
      debug: None,
    }
  }

  accessors! {
    ref ident: Ident, "the enum's name" => ident_mut, set_ident, with_ident;

    /// Every impl carries them, with their where-clause.
    ref generics: Generics, "the enum's generics" => generics_mut, set_generics, with_generics;

    /// It is the default visibility of every generated method unless `method_vis` overrides it,
    /// and of the parse error.
    ref vis: Visibility, "the enum's visibility" => vis_mut, set_vis, with_vis;

    /// The type-level bare `vis = …`: the default visibility for every generated method of the
    /// enum, unless a variant or entry sets its own `vis`.
    option method_vis: Visibility, "the default visibility of the enum's generated methods" =>
      method_vis_mut, set_method_vis, with_method_vis,
      maybe_set_method_vis, maybe_with_method_vis, clear_method_vis, without_method_vis,
      take_method_vis;

    /// `crate = …`: generated code reaches the runtime through it, `::vitrina` by default.
    ref crate_path: Path, "the path of the vitrina runtime" =>
      crate_path_mut, set_crate_path, with_crate_path;

    /// The whole item writes them on the enum, apart from its derives and its docs.
    list item_attrs: Attribute, "the enum's attributes" =>
      item_attrs_mut, set_item_attrs, with_item_attrs,
      push_item_attr, with_item_attr, item_attrs_extend, insert_item_attr, remove_item_attr,
      pop_item_attr, item_attrs_retain, item_attrs_truncate, take_item_attrs;

    /// The whole item writes them in one `#[derive(...)]`.
    list derives: Path, "the enum's derives" =>
      derives_mut, set_derives, with_derives,
      push_derive, with_derive, derives_extend, insert_derive, remove_derive, pop_derive,
      derives_retain, derives_truncate, take_derives;

    /// One string per line, as `///` gives them.
    list docs: String, "the enum's documentation" =>
      docs_mut, set_docs, with_docs,
      push_doc, with_doc, docs_extend, insert_doc, remove_doc, pop_doc,
      docs_retain, docs_truncate, take_docs;

    /// In declaration order.
    list variants: VariantModel, "the enum's variants" =>
      variants_mut, set_variants, with_variants,
      push_variant, with_variant, variants_extend, insert_variant, remove_variant, pop_variant,
      variants_retain, variants_truncate, take_variants;

    /// The type-level entries, which every variant inherits: `is` is on, and `unwrap` and
    /// `try_unwrap` reach the newtype variants once an entry switches them on.
    ref defaults: VariantFamilies, "the type-level entries" =>
      defaults_mut, set_defaults, with_defaults;

    /// `as_str`: `None` generates none.
    option as_str: AsStrSpec, "the enum's `as_str`" =>
      as_str_mut, set_as_str, with_as_str,
      maybe_set_as_str, maybe_with_as_str, clear_as_str, without_as_str, take_as_str;

    /// `display`: `impl Display`, which writes `as_str()`, so it needs `as_str`.
    copy display: bool, "whether the enum implements `Display`" =>
      display_mut, set_display, with_display;

    /// `from_str(...)`: `None` generates none.
    option parse: FromStrSpec, "the enum's `from_str`" =>
      parse_mut, set_parse, with_parse,
      maybe_set_parse, maybe_with_parse, clear_parse, without_parse, take_parse;

    /// `rename_all = "…"`: the case of the strings of the variants without a `str`.
    option_copy rename_all: RenameRule, "the case of the variants' strings" =>
      rename_all_mut, set_rename_all, with_rename_all,
      maybe_set_rename_all, maybe_with_rename_all, clear_rename_all, without_rename_all,
      take_rename_all;

    copy view_impl: ViewImpl, "the view impls of the enum itself" =>
      view_impl_mut, set_view_impl, with_view_impl;

    /// `debug = stdout | stderr | "path"`: where the expansion is printed.
    option debug: DebugOut, "where the expansion is printed" =>
      debug_mut, set_debug, with_debug,
      maybe_set_debug, maybe_with_debug, clear_debug, without_debug, take_debug;
  }

  /// Returns the string of the variant at `index`: its `str`, or its name under `rename_all`, or
  /// its name.
  ///
  /// # Panics
  ///
  /// If `index` is out of bounds.
  pub fn variant_string(&self, index: usize) -> String {
    let variant = &self.variants[index];
    super::strings::variant_string(variant.ident(), variant.str(), self.rename_all)
  }
}

/// `::vitrina`.
fn default_crate_path() -> Path {
  let mut segments = Punctuated::new();
  segments.push(PathSegment::from(Ident::new("vitrina", Span::call_site())));
  Path {
    leading_colon: Some(Default::default()),
    segments,
  }
}
