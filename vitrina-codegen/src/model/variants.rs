//! The model of an enum whose variants with named fields each hold a struct of their own.

use proc_macro2::{Ident, TokenStream};
use syn::{Fields, GenericParam, ItemEnum, Path, Visibility, ext::IdentExt};

use super::merge::{PathRef, cfg_text, check_path};
use crate::{EntrySite, ModelError, Rule, Site};

/// An enum, and how each of its variants with named fields becomes a newtype variant around a
/// struct with those fields, private.
///
/// It is what `#[vitrina::variants]` reads, and [`emit_item`](VariantStructs::emit_item) writes
/// the enum and the structs. A struct is named after its variant. It takes the enum's visibility,
/// its derives of `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash`, and
/// `#[derive(View)]`.
#[derive(Clone, Debug)]
pub struct VariantStructs {
  item: ItemEnum,
  specs: Vec<VariantStructSpec>,
  crate_path: Option<Path>,
  prefix: Option<Ident>,
  suffix: Option<Ident>,
  derives: Vec<Path>,
  view: Option<TokenStream>,
}

impl VariantStructs {
  /// Creates the model of `item` with no option set.
  pub fn new(item: ItemEnum) -> Self {
    let specs = vec![VariantStructSpec::new(); item.variants.len()];
    Self {
      item,
      specs,
      crate_path: None,
      prefix: None,
      suffix: None,
      derives: Vec::new(),
      view: None,
    }
  }

  /// Returns the enum as it was given.
  pub const fn item(&self) -> &ItemEnum {
    &self.item
  }

  /// Returns the options of the variant at `index`.
  ///
  /// # Panics
  ///
  /// If `index` is out of bounds.
  pub fn spec(&self, index: usize) -> &VariantStructSpec {
    &self.specs[index]
  }

  /// Returns the options of the variant at `index`, mutably.
  ///
  /// # Panics
  ///
  /// If `index` is out of bounds.
  pub fn spec_mut(&mut self, index: usize) -> &mut VariantStructSpec {
    &mut self.specs[index]
  }

  accessors! {
    /// `crate = …`: the structs derive `View` through it, and hand it to their own `#[view]`.
    /// Without it they use `::vitrina`.
    option crate_path: Path, "the path of the vitrina runtime" =>
      crate_path_mut, set_crate_path, with_crate_path,
      maybe_set_crate_path, maybe_with_crate_path, clear_crate_path, without_crate_path,
      take_crate_path;

    /// `prefix = …`: it goes before the variant's name.
    option prefix: Ident, "the prefix of the structs' names" =>
      prefix_mut, set_prefix, with_prefix,
      maybe_set_prefix, maybe_with_prefix, clear_prefix, without_prefix, take_prefix;

    /// `suffix = …`: it goes after the variant's name.
    option suffix: Ident, "the suffix of the structs' names" =>
      suffix_mut, set_suffix, with_suffix,
      maybe_set_suffix, maybe_with_suffix, clear_suffix, without_suffix, take_suffix;

    /// `derive(…)`: every struct has them beside those it takes from the enum.
    list derives: Path, "the derives added to the structs" =>
      derives_mut, set_derives, with_derives,
      push_derive, with_derive, derives_extend, insert_derive, remove_derive, pop_derive,
      derives_retain, derives_truncate, take_derives;

    /// `view(…)`: what stands in each struct's `#[view(...)]`, in place of
    /// `new(vis = pub(crate))`.
    option view: TokenStream, "the options of the structs' `View`" =>
      view_mut, set_view, with_view,
      maybe_set_view, maybe_with_view, clear_view, without_view, take_view;
  }

  /// Returns the name of the struct of the variant at `index`: its `rename`, or its own name
  /// between the `prefix` and the `suffix`.
  ///
  /// # Panics
  ///
  /// If `index` is out of bounds.
  pub fn struct_ident(&self, index: usize) -> Ident {
    if let Some(rename) = self.specs[index].rename() {
      return crate::emit::names::explicit_method_ident(rename);
    }
    let ident = &self.item.variants[index].ident;
    if self.prefix.is_none() && self.suffix.is_none() {
      return ident.clone();
    }
    let part = |part: &Option<Ident>| {
      part
        .as_ref()
        .map(|part| part.unraw().to_string())
        .unwrap_or_default()
    };
    let name = format!(
      "{}{}{}",
      part(&self.prefix),
      ident.unraw(),
      part(&self.suffix)
    );
    crate::emit::names::method_ident(&name, ident.span())
  }

  /// Checks that each variant's struct can be written and named.
  ///
  /// # Errors
  ///
  /// The first rule a variant breaks.
  pub fn check(&self) -> Result<(), ModelError> {
    if let Some(crate_path) = &self.crate_path {
      check_path(PathRef::Module(crate_path)).map_err(|rule| {
        ModelError::new(Site::item().with_entry(EntrySite::new("crate", 0)), rule)
      })?;
    }
    for derive in &self.derives {
      check_path(PathRef::Module(derive)).map_err(|rule| ModelError::new(Site::item(), rule))?;
    }
    let mut taken: Vec<(Ident, Vec<String>)> = Vec::new();
    for (index, variant) in self.item.variants.iter().enumerate() {
      let refuse = |rule| {
        Err(ModelError::new(
          Site::variant(index, variant.ident.clone()),
          rule,
        ))
      };
      for derive in self.specs[index].derives() {
        check_path(PathRef::Module(derive))
          .map_err(|rule| ModelError::new(Site::variant(index, variant.ident.clone()), rule))?;
      }
      let Fields::Named(fields) = &variant.fields else {
        if !self.specs[index].is_empty() {
          return refuse(Rule::VariantStructWithoutFields);
        }
        continue;
      };
      if fields.named.is_empty() {
        return refuse(Rule::EmptyNamedVariant);
      }
      let non_exhaustive = crate::emit::select_attrs(&variant.attrs, &|meta| {
        crate::emit::is_builtin(meta.path(), "non_exhaustive")
      });
      if !non_exhaustive.is_empty() {
        return refuse(Rule::NonExhaustiveVariant);
      }
      if fields
        .named
        .iter()
        .any(|field| !matches!(field.vis, Visibility::Inherited))
      {
        return refuse(Rule::VisibilityInVariant);
      }

      let ident = self.struct_ident(index);
      let name = ident.unraw();
      let is_param = self.item.generics.params.iter().any(|param| match param {
        GenericParam::Lifetime(_) => false,
        GenericParam::Type(param) => param.ident.unraw() == name,
        GenericParam::Const(param) => param.ident.unraw() == name,
      });
      if is_param || self.item.ident.unraw() == name {
        return refuse(Rule::VariantStructNameTaken(ident));
      }
      let cfgs = cfg_text(&variant.attrs);
      if taken.iter().any(|(other, other_cfgs)| {
        *other == name && (cfgs.is_empty() || other_cfgs.is_empty() || cfgs == *other_cfgs)
      }) {
        return refuse(Rule::DuplicateVariantStruct(ident));
      }
      taken.push((name, cfgs));
    }
    crate::emit::check_variant_self_hidden_by_param(&self.item)?;
    Ok(())
  }
}

/// The options of one variant's struct: what its `#[variant(...)]` says.
#[derive(Clone, Debug, Default)]
pub struct VariantStructSpec {
  rename: Option<Ident>,
  derives: Vec<Path>,
  view: Option<TokenStream>,
}

impl VariantStructSpec {
  /// Creates the options with none set.
  pub fn new() -> Self {
    Self::default()
  }

  accessors! {
    /// `rename = …`: the whole name, to which no `prefix` and no `suffix` is added.
    option rename: Ident, "the struct's name" =>
      rename_mut, set_rename, with_rename,
      maybe_set_rename, maybe_with_rename, clear_rename, without_rename, take_rename;

    /// `derive(…)`: the struct has them beside the enum's.
    list derives: Path, "the derives added to the struct" =>
      derives_mut, set_derives, with_derives,
      push_derive, with_derive, derives_extend, insert_derive, remove_derive, pop_derive,
      derives_retain, derives_truncate, take_derives;

    /// `view(…)`: what stands in the struct's `#[view(...)]`, in place of the enum's `view(…)`.
    option view: TokenStream, "the options of the struct's `View`" =>
      view_mut, set_view, with_view,
      maybe_set_view, maybe_with_view, clear_view, without_view, take_view;
  }

  fn is_empty(&self) -> bool {
    self.rename.is_none() && self.derives.is_empty() && self.view.is_none()
  }
}
