//! The optional-collection tables (`option_vec`, `option_map`, `option_members`): the field kind,
//! and the switch and options of each row.

use super::{CommonOptions, OptionMapRow, OptionSetRow, OptionVecRow, ShapeWord};

/// The number of rows in each table. The row enums export no count, so that a row added later
/// changes no type.
const VEC_ROWS: usize = OptionVecRow::ALL.len();
const MAP_ROWS: usize = OptionMapRow::ALL.len();
const SET_ROWS: usize = OptionSetRow::ALL.len();

/// Which optional-collection table a field carries (`option_vec`, `option_map` or
/// `option_members`).
///
/// An optional-collection table is orthogonal to [`FieldShape`](crate::FieldShape): it may stand
/// alone on a plain field, beside `option`, or beside its matching collection shape (`vec` with
/// `option_vec`, `map` with `option_map`, `members` with `option_members`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OptionCollection {
  /// `option_vec`: the field is a `vitrina::OptionalSequence`.
  Vec,
  /// `option_map`: the field is a `vitrina::OptionalMapping`.
  Map,
  /// `option_members`: the field is a `vitrina::OptionalSet`.
  Members,
}

impl OptionCollection {
  /// Returns the shape word of this optional-collection table.
  pub const fn word(self) -> ShapeWord {
    match self {
      Self::Vec => ShapeWord::OptionVec,
      Self::Map => ShapeWord::OptionMap,
      Self::Members => ShapeWord::OptionMembers,
    }
  }
}

/// One row of the `option_vec` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as `option_vec(or_empty(rename = tags_slice))`
/// writes them, and appends `bound`. `name` and `const` are refused: a row has one method, and no
/// row is `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionVecMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl OptionVecMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `option_vec(...)`, then the row's default.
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

impl Default for OptionVecMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `option_vec` table: one row per [`OptionVecRow`].
///
/// It applies to a field with the `option_vec` word. At type level it gives switch defaults for
/// every `option_vec` field and nothing else: a row there takes no option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionVecTable {
  rows: Box<[OptionVecMethodSpec; VEC_ROWS]>,
}

impl OptionVecTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { OptionVecMethodSpec::new() }; VEC_ROWS]),
    }
  }

  /// Returns the row of `row`.
  pub fn row(&self, row: OptionVecRow) -> &OptionVecMethodSpec {
    &self.rows[row.index()]
  }

  /// Returns the row of `row`, mutably.
  pub fn row_mut(&mut self, row: OptionVecRow) -> &mut OptionVecMethodSpec {
    &mut self.rows[row.index()]
  }

  /// Sets the row of `row`.
  pub fn set_row(&mut self, row: OptionVecRow, spec: OptionVecMethodSpec) -> &mut Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Sets the row of `row`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, row: OptionVecRow, spec: OptionVecMethodSpec) -> Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Returns whether a row is written.
  pub(crate) fn is_written(&self) -> bool {
    self.rows.iter().any(OptionVecMethodSpec::is_written)
  }
}

impl Default for OptionVecTable {
  fn default() -> Self {
    Self::new()
  }
}

/// One row of the `option_map` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as `option_map(map_mut(rename = edit_scores))`
/// writes them, and appends `bound`. `name` and `const` are refused: a row has one method, and no
/// row is `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionMapMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl OptionMapMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `option_map(...)`, then the row's default.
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

impl Default for OptionMapMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `option_map` table: one row per [`OptionMapRow`].
///
/// It applies to a field with the `option_map` word. At type level it gives switch defaults for
/// every `option_map` field and nothing else: a row there takes no option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionMapTable {
  rows: Box<[OptionMapMethodSpec; MAP_ROWS]>,
}

impl OptionMapTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { OptionMapMethodSpec::new() }; MAP_ROWS]),
    }
  }

  /// Returns the row of `row`.
  pub fn row(&self, row: OptionMapRow) -> &OptionMapMethodSpec {
    &self.rows[row.index()]
  }

  /// Returns the row of `row`, mutably.
  pub fn row_mut(&mut self, row: OptionMapRow) -> &mut OptionMapMethodSpec {
    &mut self.rows[row.index()]
  }

  /// Sets the row of `row`.
  pub fn set_row(&mut self, row: OptionMapRow, spec: OptionMapMethodSpec) -> &mut Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Sets the row of `row`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, row: OptionMapRow, spec: OptionMapMethodSpec) -> Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Returns whether a row is written.
  pub(crate) fn is_written(&self) -> bool {
    self.rows.iter().any(OptionMapMethodSpec::is_written)
  }
}

impl Default for OptionMapTable {
  fn default() -> Self {
    Self::new()
  }
}

/// One row of the `option_members` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as
/// `option_members(set_none(rename = drop_tags))` writes them, and appends `bound`. `name` and
/// `const` are refused: a row has one method, and no row is `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionSetMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl OptionSetMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `option_members(...)`, then the row's default.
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

impl Default for OptionSetMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `option_members` table: one row per [`OptionSetRow`].
///
/// It applies to a field with the `option_members` word. At type level it gives switch defaults
/// for every `option_members` field and nothing else: a row there takes no option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionSetTable {
  rows: Box<[OptionSetMethodSpec; SET_ROWS]>,
}

impl OptionSetTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { OptionSetMethodSpec::new() }; SET_ROWS]),
    }
  }

  /// Returns the row of `row`.
  pub fn row(&self, row: OptionSetRow) -> &OptionSetMethodSpec {
    &self.rows[row.index()]
  }

  /// Returns the row of `row`, mutably.
  pub fn row_mut(&mut self, row: OptionSetRow) -> &mut OptionSetMethodSpec {
    &mut self.rows[row.index()]
  }

  /// Sets the row of `row`.
  pub fn set_row(&mut self, row: OptionSetRow, spec: OptionSetMethodSpec) -> &mut Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Sets the row of `row`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, row: OptionSetRow, spec: OptionSetMethodSpec) -> Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Returns whether a row is written.
  pub(crate) fn is_written(&self) -> bool {
    self.rows.iter().any(OptionSetMethodSpec::is_written)
  }
}

impl Default for OptionSetTable {
  fn default() -> Self {
    Self::new()
  }
}
