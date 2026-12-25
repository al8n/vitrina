//! The `vec` table: the switch and the options of each row.

use super::{CommonOptions, VecKey};

/// One row of the `vec` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as `vec(push(rename = add_tag))` writes them,
/// and appends `bound`. `name` and `const` are refused: a row has one method, and no row is
/// `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VecMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl VecMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `vec(...)`, then the row's default.
    option_copy enabled: bool, "whether the row is switched on" =>
      enabled_mut, set_enabled, with_enabled,
      maybe_set_enabled, maybe_with_enabled, clear_enabled, without_enabled, take_enabled;

    ref common: CommonOptions, "the options of the row's method" =>
      common_mut, set_common, with_common;
  }

  /// Returns whether the row is written at all: switched either way, or given an option.
  pub(crate) fn is_written(&self) -> bool {
    self.enabled.is_some() || !self.common.is_empty()
  }
}

impl Default for VecMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `vec` table: one row per [`VecKey`].
///
/// It applies to a field with the `vec` word. At type level it gives switch defaults for every
/// `vec` field and nothing else: a row there takes no option, and `item` is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VecTable {
  rows: Box<[VecMethodSpec; VecKey::COUNT]>,
  take: bool,
  replace: bool,
}

impl VecTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { VecMethodSpec::new() }; VecKey::COUNT]),
      take: true,
      replace: false,
    }
  }

  /// At type level, whether the `vec` word switches the `take` family on for a `vec` field:
  /// `vec(take = false)` turns that default off. A field's own unnamed `take` entry turns it back
  /// on, and its named `take` entries add only themselves.
  pub const fn take(&self) -> bool {
    self.take
  }

  /// Sets whether the `vec` word switches the `take` family on.
  pub fn set_take(&mut self, take: bool) -> &mut Self {
    self.take = take;
    self
  }

  /// Sets whether the `vec` word switches the `take` family on, and returns `self`.
  #[must_use]
  pub fn with_take(mut self, take: bool) -> Self {
    self.take = take;
    self
  }

  /// At type level, whether the `vec` word switches the `replace` family on for a `vec` field
  /// (`false` by default): `vec(replace)` turns it on for every `vec` field. A field's own
  /// `skip(replace)` or `vec(replace = false)` turns it off.
  pub const fn replace(&self) -> bool {
    self.replace
  }

  /// Sets whether the `vec` word switches the `replace` family on.
  pub fn set_replace(&mut self, replace: bool) -> &mut Self {
    self.replace = replace;
    self
  }

  /// Sets whether the `vec` word switches the `replace` family on, and returns `self`.
  #[must_use]
  pub fn with_replace(mut self, replace: bool) -> Self {
    self.replace = replace;
    self
  }

  /// Returns the row of `key`.
  pub fn row(&self, key: VecKey) -> &VecMethodSpec {
    &self.rows[key.index()]
  }

  /// Returns the row of `key`, mutably.
  pub fn row_mut(&mut self, key: VecKey) -> &mut VecMethodSpec {
    &mut self.rows[key.index()]
  }

  /// Sets the row of `key`.
  pub fn set_row(&mut self, key: VecKey, row: VecMethodSpec) -> &mut Self {
    self.rows[key.index()] = row;
    self
  }

  /// Sets the row of `key`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, key: VecKey, row: VecMethodSpec) -> Self {
    self.rows[key.index()] = row;
    self
  }

  /// Returns whether a row is written.
  pub(crate) fn is_written(&self) -> bool {
    self.rows.iter().any(VecMethodSpec::is_written)
  }
}

impl Default for VecTable {
  fn default() -> Self {
    Self::new()
  }
}
