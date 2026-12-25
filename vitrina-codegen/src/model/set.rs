//! The `members` table: the switch and the options of each row.

use super::{CommonOptions, SetRow};

/// The number of rows. [`SetRow`] exports no count, so that a row added later changes no type.
const ROWS: usize = SetRow::ALL.len();

/// One row of the `members` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as `members(contains(rename = has_tag))` writes
/// them, and appends `bound`. `name` and `const` are refused: a row has one method, and no row is
/// `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl SetMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `members(...)`, then the row's default.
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

impl Default for SetMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `members` table: one row per [`SetRow`].
///
/// It applies to a field with the `members` word. At type level it gives switch defaults for
/// every `members` field and nothing else: a row there takes no option, and `item` is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetTable {
  rows: Box<[SetMethodSpec; ROWS]>,
  take: bool,
  replace: bool,
}

impl SetTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { SetMethodSpec::new() }; ROWS]),
      take: true,
      replace: false,
    }
  }

  /// At type level, whether the `members` word switches the `take` family on for a `members`
  /// field: `members(take = false)` turns that default off. A field's own unnamed `take` entry
  /// turns it back on, and its named `take` entries add only themselves.
  ///
  /// `take` needs `F: Default`, which a set whose hasher has no `Default` lacks; such a field
  /// writes `members(take = false)`.
  pub const fn take(&self) -> bool {
    self.take
  }

  /// Sets whether the `members` word switches the `take` family on.
  pub fn set_take(&mut self, take: bool) -> &mut Self {
    self.take = take;
    self
  }

  /// Sets whether the `members` word switches the `take` family on, and returns `self`.
  #[must_use]
  pub fn with_take(mut self, take: bool) -> Self {
    self.take = take;
    self
  }

  /// At type level, whether the `members` word switches the `replace` family on for a `members`
  /// field (`false` by default): `members(replace)` turns it on for every `members` field. A
  /// field's own `skip(replace)` or `members(replace = false)` turns it off.
  pub const fn replace(&self) -> bool {
    self.replace
  }

  /// Sets whether the `members` word switches the `replace` family on.
  pub fn set_replace(&mut self, replace: bool) -> &mut Self {
    self.replace = replace;
    self
  }

  /// Sets whether the `members` word switches the `replace` family on, and returns `self`.
  #[must_use]
  pub fn with_replace(mut self, replace: bool) -> Self {
    self.replace = replace;
    self
  }

  /// Returns the row of `row`.
  pub fn row(&self, row: SetRow) -> &SetMethodSpec {
    &self.rows[row.index()]
  }

  /// Returns the row of `row`, mutably.
  pub fn row_mut(&mut self, row: SetRow) -> &mut SetMethodSpec {
    &mut self.rows[row.index()]
  }

  /// Sets the row of `row`.
  pub fn set_row(&mut self, row: SetRow, spec: SetMethodSpec) -> &mut Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Sets the row of `row`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, row: SetRow, spec: SetMethodSpec) -> Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Returns whether a row is written.
  pub(crate) fn is_written(&self) -> bool {
    self.rows.iter().any(SetMethodSpec::is_written)
  }
}

impl Default for SetTable {
  fn default() -> Self {
    Self::new()
  }
}
