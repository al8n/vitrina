//! The variant model and the families of methods a variant or an enum asks for.

use proc_macro2::Ident;
use syn::{Attribute, Type, Visibility};

use super::{CommonOptions, VariantFamily, spec::FamilySpec, spec::common_spec};

/// The shape of a variant: what follows its name.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VariantShape {
  /// `V`.
  Unit,
  /// `V(A, B)`, with the types of its fields. With one field it is a newtype, whose value
  /// `unwrap` and `try_unwrap` return.
  Tuple(Vec<Type>),
  /// `V { a: A }`, with the names and the types of its fields.
  Named(Vec<(Ident, Type)>),
}

/// A variant: its name, its shape, what the whole item keeps on it, the methods it asks for, and
/// its strings.
///
/// Every shape is supported. The predicates match any shape. `unwrap` and `try_unwrap` need a
/// newtype with one unnamed field, whose value they return. They are refused for other shapes.
/// The string forms need every variant to be a unit variant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantModel {
  ident: Ident,
  rename: Option<Ident>,
  method_vis: Option<Visibility>,
  shape: VariantShape,
  docs: Vec<String>,
  attrs: Vec<Attribute>,
  cfgs: Vec<Attribute>,
  payload_deprecation_allow: Option<Attribute>,
  families: VariantFamilies,
  str: Option<String>,
  aliases: Vec<String>,
}

impl VariantModel {
  /// Creates the unit variant `ident`, with no entry of its own.
  pub const fn new(ident: Ident) -> Self {
    Self {
      ident,
      rename: None,
      method_vis: None,
      shape: VariantShape::Unit,
      docs: Vec::new(),
      attrs: Vec::new(),
      cfgs: Vec::new(),
      payload_deprecation_allow: None,
      families: VariantFamilies::new(),
      str: None,
      aliases: Vec::new(),
    }
  }

  /// Returns whether the variant is a unit variant.
  pub const fn is_unit(&self) -> bool {
    matches!(self.shape, VariantShape::Unit)
  }

  /// The type inside a newtype variant, one unnamed field, which `unwrap` and `try_unwrap`
  /// return; `None` for any other shape.
  pub fn payload(&self) -> Option<&Type> {
    match &self.shape {
      VariantShape::Tuple(types) if types.len() == 1 => types.first(),
      _ => None,
    }
  }

  /// Makes the variant a newtype of `payload`.
  pub fn set_payload(&mut self, payload: Type) -> &mut Self {
    self.shape = VariantShape::Tuple(vec![payload]);
    self
  }

  /// Makes the variant a newtype of `payload`, and returns `self`.
  #[must_use]
  pub fn with_payload(mut self, payload: Type) -> Self {
    self.shape = VariantShape::Tuple(vec![payload]);
    self
  }

  /// Retains only the deprecation guard for a derive input's newtype payload.
  #[doc(hidden)]
  pub fn set_payload_deprecation_from_attrs(&mut self, attrs: &[Attribute]) -> &mut Self {
    self.payload_deprecation_allow =
      crate::emit::deprecation_allow_for(attrs).map(|allow| syn::parse_quote!(#allow));
    self
  }

  pub(crate) fn payload_deprecation_allow(&self) -> Option<&Attribute> {
    self.payload_deprecation_allow.as_ref()
  }

  accessors! {
    ref ident: Ident, "the variant's name" => ident_mut, set_ident, with_ident;

    /// The variant's `rename = …`: the stem of its method names, in place of the snake case of
    /// its name.
    option rename: Ident, "the stem of the variant's method names" =>
      rename_mut, set_rename, with_rename,
      maybe_set_rename, maybe_with_rename, clear_rename, without_rename, take_rename;

    /// The variant's bare `vis = …`: the default visibility for every method generated for this
    /// variant, unless the entry sets its own `vis`.
    option method_vis: Visibility, "the default visibility of the variant's generated methods" =>
      method_vis_mut, set_method_vis, with_method_vis,
      maybe_set_method_vis, maybe_with_method_vis, clear_method_vis, without_method_vis,
      take_method_vis;

    /// The variant's shape: unit, a tuple, or named fields.
    ref shape: VariantShape, "the variant's shape" => shape_mut, set_shape, with_shape;

    /// One string per line, as `///` gives them.
    list docs: String, "the variant's documentation" =>
      docs_mut, set_docs, with_docs,
      push_doc, with_doc, docs_extend, insert_doc, remove_doc, pop_doc,
      docs_retain, docs_truncate, take_docs;

    /// The attributes the whole item keeps on the variant, such as `#[deprecated]` or
    /// `#[serde(rename = …)]`, apart from its docs and its `cfg`s.
    list attrs: Attribute, "the variant's other attributes" =>
      attrs_mut, set_attrs, with_attrs,
      push_attr, with_attr, attrs_extend, insert_attr, remove_attr, pop_attr,
      attrs_retain, attrs_truncate, take_attrs;

    /// Each is a whole `#[cfg(...)]` attribute. The variant's methods and its arms in the
    /// generated matches carry them.
    list cfgs: Attribute, "the variant's `cfg` attributes" =>
      cfgs_mut, set_cfgs, with_cfgs,
      push_cfg, with_cfg, cfgs_extend, insert_cfg, remove_cfg, pop_cfg,
      cfgs_retain, cfgs_truncate, take_cfgs;

    ref families: VariantFamilies, "the methods the variant asks for" =>
      families_mut, set_families, with_families;

    /// `str = "…"`: the variant's string for `as_str` and `from_str`, in place of its name under
    /// the enum's `rename_all`.
    option_str str, "the variant's string" =>
      str_mut, set_str, with_str,
      maybe_set_str, maybe_with_str, clear_str, without_str, take_str;

    /// `alias = "…"`: other strings that `from_str` accepts for the variant.
    list aliases: String, "the variant's aliases" =>
      aliases_mut, set_aliases, with_aliases,
      push_alias, with_alias, aliases_extend, insert_alias, remove_alias, pop_alias,
      aliases_retain, aliases_truncate, take_aliases;
  }
}

/// The method families a variant asks for, or, at type level, the defaults every variant
/// inherits.
///
/// They merge as a field's families do. `is` is on by default; `unwrap` and `try_unwrap` are
/// opt-in, and a type-level entry of them reaches the newtype variants only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantFamilies {
  skip_all: bool,
  skips: Vec<VariantFamily>,
  predicates: Vec<IsSpec>,
  unwraps: Vec<UnwrapSpec>,
  try_unwraps: Vec<TryUnwrapSpec>,
}

impl VariantFamilies {
  /// Creates a set with no entry and no skip.
  pub const fn new() -> Self {
    Self {
      skip_all: false,
      skips: Vec::new(),
      predicates: Vec::new(),
      unwraps: Vec::new(),
      try_unwraps: Vec::new(),
    }
  }

  /// Returns whether `skip` switches `family` off here: alone, or by naming it.
  pub fn skips_family(&self, family: VariantFamily) -> bool {
    self.skip_all || self.skips.contains(&family)
  }

  accessors! {
    /// `skip` alone: every family is off, and an entry of any family is refused.
    copy skip_all: bool, "whether `skip` switches every family off" =>
      skip_all_mut, set_skip_all, with_skip_all;

    /// `skip(unwrap)`: those families are off.
    list skips: VariantFamily, "the families that `skip(...)` switches off" =>
      skips_mut, set_skips, with_skips,
      push_skip, with_skip, skips_extend, insert_skip, remove_skip, pop_skip,
      skips_retain, skips_truncate, take_skips;

    list predicates: IsSpec, "the `is` entries" =>
      predicates_mut, set_predicates, with_predicates,
      push_predicate, with_predicate, predicates_extend, insert_predicate, remove_predicate,
      pop_predicate, predicates_retain, predicates_truncate, take_predicates;

    list unwraps: UnwrapSpec, "the `unwrap` entries" =>
      unwraps_mut, set_unwraps, with_unwraps,
      push_unwrap, with_unwrap, unwraps_extend, insert_unwrap, remove_unwrap, pop_unwrap,
      unwraps_retain, unwraps_truncate, take_unwraps;

    list try_unwraps: TryUnwrapSpec, "the `try_unwrap` entries" =>
      try_unwraps_mut, set_try_unwraps, with_try_unwraps,
      push_try_unwrap, with_try_unwrap, try_unwraps_extend, insert_try_unwrap,
      remove_try_unwrap, pop_try_unwrap, try_unwraps_retain, try_unwraps_truncate,
      take_try_unwraps;
  }
}

impl Default for VariantFamilies {
  fn default() -> Self {
    Self::new()
  }
}

common_spec! {
  /// An entry of `is`: `const fn is_v(&self) -> bool`.
  IsSpec, VariantFamily::Is.word()
}

common_spec! {
  /// An entry of `unwrap`, for a newtype variant `V(T)`: `fn unwrap_v(self) -> T`,
  /// `fn unwrap_v_ref(&self) -> &T` and `fn unwrap_v_mut(&mut self) -> &mut T`, which panic with
  /// the name of the variant found.
  ///
  /// The three come together. `const` applies to the owned one, which is `const` only where the
  /// enum has no drop glue; the `_ref` and `_mut` ones are always `const`. `rename` renames the
  /// owned one, and the other two take its name as their stem.
  UnwrapSpec, VariantFamily::Unwrap.word()
}

common_spec! {
  /// An entry of `try_unwrap`, for a newtype variant `V(T)`:
  /// `fn try_unwrap_v(self) -> Result<T, Self>`,
  /// `fn try_unwrap_v_ref(&self) -> Result<&T, &Self>` and
  /// `fn try_unwrap_v_mut(&mut self) -> Result<&mut T, &mut Self>`.
  ///
  /// The three come together, as `unwrap`'s do, with the same `const` and `rename`.
  TryUnwrapSpec, VariantFamily::TryUnwrap.word()
}
