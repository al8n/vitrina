//! The `map` table: the switch and the options of each row.

use super::{CommonOptions, MapRow};

/// The number of rows. [`MapRow`] exports no count, so that a row added later changes no type.
const ROWS: usize = MapRow::ALL.len();

/// One row of the `map` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as `map(get(rename = score_of))` writes them,
/// and appends `bound`. `name` and `const` are refused: a row has one method, and no row is
/// `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl MapMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `map(...)`, then the row's default.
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

impl Default for MapMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `map` table: one row per [`MapRow`].
///
/// It applies to a field with the `map` word. At type level it gives switch defaults for every
/// `map` field and nothing else: a row there takes no option, and `item` is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapTable {
  rows: Box<[MapMethodSpec; ROWS]>,
  take: Option<bool>,
  replace: Option<bool>,
}

impl MapTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { MapMethodSpec::new() }; ROWS]),
      take: None,
      replace: None,
    }
  }

  accessors! {
    /// At type level, whether the `map` word switches the `take` family on for a `map` field:
    /// `Some(true)` is `map(take)`, `Some(false)` is `map(take = false)`, and `None` leaves the
    /// default on. A field's own unnamed `take` entry turns it back on, and its named `take`
    /// entries add only themselves.
    ///
    /// `take` needs `F: Default`, which a map whose hasher has no `Default` lacks; such a field
    /// writes `map(take = false)`.
    option_copy take: bool, "whether the `map` word switches the `take` family on" =>
      take_mut, set_take, with_take,
      maybe_set_take, maybe_with_take, clear_take, without_take, take_take;

    /// At type level, whether the `map` word switches the `replace` family on for a `map` field:
    /// `Some(true)` is `map(replace)`, `Some(false)` is `map(replace = false)`, and `None` leaves
    /// the default off. A field's own `skip(replace)` or `map(replace = false)` turns it off.
    option_copy replace: bool, "whether the `map` word switches the `replace` family on" =>
      replace_mut, set_replace, with_replace,
      maybe_set_replace, maybe_with_replace, clear_replace, without_replace, take_replace;
  }

  /// Returns the row of `row`.
  pub fn row(&self, row: MapRow) -> &MapMethodSpec {
    &self.rows[row.index()]
  }

  /// Returns the row of `row`, mutably.
  pub fn row_mut(&mut self, row: MapRow) -> &mut MapMethodSpec {
    &mut self.rows[row.index()]
  }

  /// Sets the row of `row`.
  pub fn set_row(&mut self, row: MapRow, spec: MapMethodSpec) -> &mut Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Sets the row of `row`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, row: MapRow, spec: MapMethodSpec) -> Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Returns whether a row or switch is written.
  pub(crate) fn is_written(&self) -> bool {
    self.take.is_some() || self.replace.is_some() || self.rows.iter().any(MapMethodSpec::is_written)
  }
}

impl Default for MapTable {
  fn default() -> Self {
    Self::new()
  }
}
