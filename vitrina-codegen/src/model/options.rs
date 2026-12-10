//! The serde and clap attributes that a generator writes on a field.

use syn::Attribute;

/// The serde and clap attributes of a field, which the whole item writes on it.
///
/// A derive cannot add attributes to a field, so these serve code generators such as
/// smear-codegen, which write the struct and point `#[serde(default = …)]` and clap's defaults at
/// the field's generated default function and constant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionsSpec {
  serde_attrs: Vec<Attribute>,
  clap_attrs: Vec<Attribute>,
}

impl OptionsSpec {
  /// Creates the spec with no attribute.
  pub const fn new() -> Self {
    Self {
      serde_attrs: Vec::new(),
      clap_attrs: Vec::new(),
    }
  }

  accessors! {
    /// Each is a whole `#[serde(...)]` attribute.
    list serde_attrs: Attribute, "the field's serde attributes" =>
      serde_attrs_mut, set_serde_attrs, with_serde_attrs,
      push_serde_attr, with_serde_attr, serde_attrs_extend, insert_serde_attr,
      remove_serde_attr, pop_serde_attr, serde_attrs_retain, serde_attrs_truncate,
      take_serde_attrs;

    /// Each is a whole `#[arg(...)]` attribute.
    list clap_attrs: Attribute, "the field's clap attributes" =>
      clap_attrs_mut, set_clap_attrs, with_clap_attrs,
      push_clap_attr, with_clap_attr, clap_attrs_extend, insert_clap_attr, remove_clap_attr,
      pop_clap_attr, clap_attrs_retain, clap_attrs_truncate, take_clap_attrs;
  }
}

impl Default for OptionsSpec {
  fn default() -> Self {
    Self::new()
  }
}
