//! The optional-collection tables (`optional(seq)`, `optional(map)`, `optional(set)`): the field
//! kind, and the switch and options of each row.

use super::{CommonOptions, OptionalMapRow, OptionalSeqRow, OptionalSetRow, ShapeWord};

/// The number of rows in each table. The row enums export no count, so that a row added later
/// changes no type.
const SEQ_ROWS: usize = OptionalSeqRow::ALL.len();
const MAP_ROWS: usize = OptionalMapRow::ALL.len();
const SET_ROWS: usize = OptionalSetRow::ALL.len();

/// Which optional-collection table a field carries (`optional(seq)`, `optional(map)` or
/// `optional(set)`).
///
/// An optional-collection table is orthogonal to [`FieldShape`](crate::FieldShape): it may stand
/// alone on a plain field, beside `optional`, or beside its matching collection shape (`seq` with
/// `optional(seq)`, `map` with `optional(map)`, `set` with `optional(set)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OptionalCollection {
  /// `optional(seq)`: the field is a `vitrina::OptionalSequence`.
  Seq,
  /// `optional(map)`: the field is a `vitrina::OptionalMapping`.
  Map,
  /// `optional(set)`: the field is a `vitrina::OptionalSet`.
  Set,
}

impl OptionalCollection {
  /// Returns the shape word of this optional-collection table.
  pub const fn word(self) -> ShapeWord {
    match self {
      Self::Seq => ShapeWord::OptionalSeq,
      Self::Map => ShapeWord::OptionalMap,
      Self::Set => ShapeWord::OptionalSet,
    }
  }
}

/// One row of the `optional(seq)` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as `optional(seq(or_empty(rename = tags_slice)))`
/// writes them, and appends `bound`. `name` and `const` are refused: a row has one method, and no
/// row is `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionalSeqMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl OptionalSeqMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `optional(seq(...))`, then the row's default.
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

impl Default for OptionalSeqMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `optional(seq)` table: one row per [`OptionalSeqRow`].
///
/// It applies to a field with the `optional(seq)` word. At type level it gives switch defaults for
/// every `optional(seq)` field and nothing else: a row there takes no option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionalSeqTable {
  rows: Box<[OptionalSeqMethodSpec; SEQ_ROWS]>,
}

impl OptionalSeqTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { OptionalSeqMethodSpec::new() }; SEQ_ROWS]),
    }
  }

  /// Returns the row of `row`.
  pub fn row(&self, row: OptionalSeqRow) -> &OptionalSeqMethodSpec {
    &self.rows[row.index()]
  }

  /// Returns the row of `row`, mutably.
  pub fn row_mut(&mut self, row: OptionalSeqRow) -> &mut OptionalSeqMethodSpec {
    &mut self.rows[row.index()]
  }

  /// Sets the row of `row`.
  pub fn set_row(&mut self, row: OptionalSeqRow, spec: OptionalSeqMethodSpec) -> &mut Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Sets the row of `row`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, row: OptionalSeqRow, spec: OptionalSeqMethodSpec) -> Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Returns whether a row is written.
  pub(crate) fn is_written(&self) -> bool {
    self.rows.iter().any(OptionalSeqMethodSpec::is_written)
  }
}

impl Default for OptionalSeqTable {
  fn default() -> Self {
    Self::new()
  }
}

/// One row of the `optional(map)` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as `optional(map(map_mut(rename = edit_scores)))`
/// writes them, and appends `bound`. `name` and `const` are refused: a row has one method, and no
/// row is `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionalMapMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl OptionalMapMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `optional(map(...))`, then the row's default.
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

impl Default for OptionalMapMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `optional(map)` table: one row per [`OptionalMapRow`].
///
/// It applies to a field with the `optional(map)` word. At type level it gives switch defaults for
/// every `optional(map)` field and nothing else: a row there takes no option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionalMapTable {
  rows: Box<[OptionalMapMethodSpec; MAP_ROWS]>,
}

impl OptionalMapTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { OptionalMapMethodSpec::new() }; MAP_ROWS]),
    }
  }

  /// Returns the row of `row`.
  pub fn row(&self, row: OptionalMapRow) -> &OptionalMapMethodSpec {
    &self.rows[row.index()]
  }

  /// Returns the row of `row`, mutably.
  pub fn row_mut(&mut self, row: OptionalMapRow) -> &mut OptionalMapMethodSpec {
    &mut self.rows[row.index()]
  }

  /// Sets the row of `row`.
  pub fn set_row(&mut self, row: OptionalMapRow, spec: OptionalMapMethodSpec) -> &mut Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Sets the row of `row`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, row: OptionalMapRow, spec: OptionalMapMethodSpec) -> Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Returns whether a row is written.
  pub(crate) fn is_written(&self) -> bool {
    self.rows.iter().any(OptionalMapMethodSpec::is_written)
  }
}

impl Default for OptionalMapTable {
  fn default() -> Self {
    Self::new()
  }
}

/// One row of the `optional(set)` table: its switch, and the options of its method.
///
/// A row takes `vis`, `attrs`, `doc` and `rename`, as
/// `optional(set(set_none(rename = drop_tags)))` writes them, and appends `bound`. `name` and
/// `const` are refused: a row has one method, and no row is `const`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionalSetMethodSpec {
  enabled: Option<bool>,
  common: CommonOptions,
}

impl OptionalSetMethodSpec {
  /// Creates a row that sets nothing.
  pub const fn new() -> Self {
    Self {
      enabled: None,
      common: CommonOptions::new(),
    }
  }

  accessors! {
    /// `Some(true)` is the key written alone or with options, `Some(false)` is `key = false`,
    /// and `None` inherits: from the type-level `optional(set(...))`, then the row's default.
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

impl Default for OptionalSetMethodSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// The `optional(set)` table: one row per [`OptionalSetRow`].
///
/// It applies to a field with the `optional(set)` word. At type level it gives switch defaults for
/// every `optional(set)` field and nothing else: a row there takes no option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionalSetTable {
  rows: Box<[OptionalSetMethodSpec; SET_ROWS]>,
}

impl OptionalSetTable {
  /// Creates a table that sets nothing.
  pub fn new() -> Self {
    Self {
      rows: Box::new([const { OptionalSetMethodSpec::new() }; SET_ROWS]),
    }
  }

  /// Returns the row of `row`.
  pub fn row(&self, row: OptionalSetRow) -> &OptionalSetMethodSpec {
    &self.rows[row.index()]
  }

  /// Returns the row of `row`, mutably.
  pub fn row_mut(&mut self, row: OptionalSetRow) -> &mut OptionalSetMethodSpec {
    &mut self.rows[row.index()]
  }

  /// Sets the row of `row`.
  pub fn set_row(&mut self, row: OptionalSetRow, spec: OptionalSetMethodSpec) -> &mut Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Sets the row of `row`, and returns `self`.
  #[must_use]
  pub fn with_row(mut self, row: OptionalSetRow, spec: OptionalSetMethodSpec) -> Self {
    self.rows[row.index()] = spec;
    self
  }

  /// Returns whether a row is written.
  pub(crate) fn is_written(&self) -> bool {
    self.rows.iter().any(OptionalSetMethodSpec::is_written)
  }
}

impl Default for OptionalSetTable {
  fn default() -> Self {
    Self::new()
  }
}
