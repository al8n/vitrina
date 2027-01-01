//! The `seq` table: the switch and the options of each row.

use super::{CommonOptions, SeqKey};

/// One row of the `seq` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as `seq(push(rename = add_tag))` writes them,
/// and appends `bound`. `name` and `const` are refused: a row has one method, and no row is
/// `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeqMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl SeqMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `seq(...)`, then the row's default.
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

impl Default for SeqMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `seq` table: one row per [`SeqKey`].
///
/// It applies to a field with the `seq` word. At type level it gives switch defaults for every
/// `seq` field and nothing else: a row there takes no option, and `item` is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeqTable {
  rows: Box<[SeqMethodSpec; SeqKey::COUNT]>,
  take: Option<bool>,
  replace: Option<bool>,
}

impl SeqTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { SeqMethodSpec::new() }; SeqKey::COUNT]),
      take: None,
      replace: None,
    }
  }

  accessors! {
    /// At type level, whether the `seq` word switches the `take` family on for a `seq` field:
    /// `Some(true)` is `seq(take)`, `Some(false)` is `seq(take = false)`, and `None` leaves the
    /// default on. A field's own unnamed `take` entry turns it back on, and its named `take`
    /// entries add only themselves.
    option_copy take: bool, "whether the `seq` word switches the `take` family on" =>
      take_mut, set_take, with_take,
      maybe_set_take, maybe_with_take, clear_take, without_take, take_take;

    /// At type level, whether the `seq` word switches the `replace` family on for a `seq` field:
    /// `Some(true)` is `seq(replace)`, `Some(false)` is `seq(replace = false)`, and `None` leaves
    /// the default off. A field's own `skip(replace)` or `seq(replace = false)` turns it off.
    option_copy replace: bool, "whether the `seq` word switches the `replace` family on" =>
      replace_mut, set_replace, with_replace,
      maybe_set_replace, maybe_with_replace, clear_replace, without_replace, take_replace;
  }

  /// Returns the row of `key`.
  pub fn row(&self, key: SeqKey) -> &SeqMethodSpec {
    &self.rows[key.index()]
  }

  /// Returns the row of `key`, mutably.
  pub fn row_mut(&mut self, key: SeqKey) -> &mut SeqMethodSpec {
    &mut self.rows[key.index()]
  }

  /// Sets the row of `key`.
  pub fn set_row(&mut self, key: SeqKey, row: SeqMethodSpec) -> &mut Self {
    self.rows[key.index()] = row;
    self
  }

  /// Sets the row of `key`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, key: SeqKey, row: SeqMethodSpec) -> Self {
    self.rows[key.index()] = row;
    self
  }

  /// Returns whether a row or switch is written.
  pub(crate) fn is_written(&self) -> bool {
    self.take.is_some() || self.replace.is_some() || self.rows.iter().any(SeqMethodSpec::is_written)
  }
}

impl Default for SeqTable {
  fn default() -> Self {
    Self::new()
  }
}
