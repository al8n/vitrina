//! The method families, the rows of the collection and optional-collection tables, and the shape
//! words, with what each word does as data.

/// A method family of a field: a word of the attribute, such as `setter`, or a row of a table: the
/// `seq`, `map`, `set`, `optional(seq)`, `optional(map)` or `optional(set)` table.
///
/// `skip(...)` names families, and a type-level `skip(...)` reaches a family that a shape word
/// switched on, as it reaches any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Family {
  /// `get`: the view, `x()`.
  Get,
  /// `mut`: the mutable view, `x_mut()`.
  Mut,
  /// `ref`: the storage, read, `x_ref()`.
  Ref,
  /// `ref_mut`: the storage, written, `x_ref_mut()`.
  RefMut,
  /// `into`: the field by value, `into_x(self)`.
  Into,
  /// `setter`: `set_x(&mut self, v)`.
  Setter,
  /// `with`: the builder, `with_x(self, v)`.
  With,
  /// `clear`: `clear_x(&mut self)`.
  Clear,
  /// `update`: `update_x(&mut self, f)`.
  Update,
  /// `maybe_set`: `maybe_set_x(&mut self, v: Option<_>)`.
  MaybeSet,
  /// `maybe_with`: `maybe_with_x(self, v: Option<_>)`.
  MaybeWith,
  /// `without`: the consuming clearer, `without_x(self)`.
  Without,
  /// `take`: `take_x(&mut self)`, through `core::mem::take` (borrows the field, so rustc refuses
  /// it on `#[repr(packed)]` structs, E0793).
  Take,
  /// `replace`: `replace_x(&mut self, v)`, through `core::mem::replace` (borrows the field, so
  /// rustc refuses it on `#[repr(packed)]` structs, E0793).
  Replace,
  /// `toggle`: `toggle_x(&mut self)`, for a `bool`.
  Toggle,
  /// `set_if`: `set_x_if(&mut self, cond)`, for a `bool`.
  SetIf,
  /// `with_if`: `with_x_if(self, cond)`, for a `bool`.
  WithIf,
  /// `ref` on an `optional` field (`skip(optional)`).
  OptionalRef,
  /// `ref_mut` on an `optional` field (`skip(optional)`).
  OptionalRefMut,
  /// `take` on an `optional` field (`skip(optional)`).
  OptionalTake,
  /// `replace` on an `optional` field (`skip(optional)`).
  OptionalReplace,
  /// A row of the `seq` table.
  Seq(SeqKey),
  /// `take` on a `seq` field (`skip(seq(take))`).
  SeqTake,
  /// `replace` on a `seq` field (`skip(seq(replace))`).
  SeqReplace,
  /// A row of the `map` table.
  Map(MapRow),
  /// `take` on a `map` field (`skip(map(take))`).
  MapTake,
  /// `replace` on a `map` field (`skip(map(replace))`).
  MapReplace,
  /// A row of the `set` table.
  Set(SetRow),
  /// `take` on a `set` field (`skip(set(take))`).
  SetTake,
  /// `replace` on a `set` field (`skip(set(replace))`).
  SetReplace,
  /// A row of the `optional(seq)` table.
  OptionalSeq(OptionalSeqRow),
  /// A row of the `optional(map)` table.
  OptionalMap(OptionalMapRow),
  /// A row of the `optional(set)` table.
  OptionalSet(OptionalSetRow),
}

impl Family {
  /// The families that are not rows of a table, in the order of the attribute's words.
  ///
  /// It is a slice, so that a family added later changes no type.
  pub const ALL_WORDS: &'static [Self] = &[
    Self::Get,
    Self::Mut,
    Self::Ref,
    Self::RefMut,
    Self::Into,
    Self::Setter,
    Self::With,
    Self::Clear,
    Self::Update,
    Self::MaybeSet,
    Self::MaybeWith,
    Self::Without,
    Self::Take,
    Self::Replace,
    Self::Toggle,
    Self::SetIf,
    Self::WithIf,
  ];

  /// Returns the word of the family, as the attribute spells it; a row of a table is spelled by
  /// its key.
  pub const fn word(self) -> &'static str {
    match self {
      Self::Get => "get",
      Self::Mut => "mut",
      Self::Ref => "ref",
      Self::RefMut => "ref_mut",
      Self::Into => "into",
      Self::Setter => "setter",
      Self::With => "with",
      Self::Clear => "clear",
      Self::Update => "update",
      Self::MaybeSet => "maybe_set",
      Self::MaybeWith => "maybe_with",
      Self::Without => "without",
      Self::Take => "take",
      Self::Replace => "replace",
      Self::Toggle => "toggle",
      Self::SetIf => "set_if",
      Self::WithIf => "with_if",
      Self::Seq(key) => key.key(),
      Self::OptionalRef => "ref",
      Self::OptionalRefMut => "ref_mut",
      Self::OptionalTake | Self::SeqTake | Self::MapTake | Self::SetTake => "take",
      Self::OptionalReplace | Self::SeqReplace | Self::MapReplace | Self::SetReplace => "replace",
      Self::Map(row) => row.key(),
      Self::Set(row) => row.key(),
      Self::OptionalSeq(row) => row.key(),
      Self::OptionalMap(row) => row.key(),
      Self::OptionalSet(row) => row.key(),
    }
  }

  /// Returns the shape word that the family needs, or `None` if it applies to every field.
  pub const fn needs(self) -> Option<ShapeWord> {
    match self {
      Self::Get
      | Self::Mut
      | Self::Ref
      | Self::RefMut
      | Self::Into
      | Self::Setter
      | Self::With
      | Self::Clear
      | Self::Update
      | Self::Without
      | Self::Take
      | Self::Replace
      | Self::Toggle
      | Self::SetIf
      | Self::WithIf => None,
      Self::MaybeSet
      | Self::MaybeWith
      | Self::OptionalRef
      | Self::OptionalRefMut
      | Self::OptionalTake
      | Self::OptionalReplace => Some(ShapeWord::Optional),
      Self::Seq(_) | Self::SeqTake | Self::SeqReplace => Some(ShapeWord::Seq),
      Self::Map(_) | Self::MapTake | Self::MapReplace => Some(ShapeWord::Map),
      Self::Set(_) | Self::SetTake | Self::SetReplace => Some(ShapeWord::Set),
      Self::OptionalSeq(_) => Some(ShapeWord::OptionalSeq),
      Self::OptionalMap(_) => Some(ShapeWord::OptionalMap),
      Self::OptionalSet(_) => Some(ShapeWord::OptionalSet),
    }
  }
}

/// A method family of a variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VariantFamily {
  /// `is`: `is_v(&self) -> bool`, const.
  Is,
  /// `unwrap`: `unwrap_v(self)`, `unwrap_v_ref(&self)` and `unwrap_v_mut(&mut self)`.
  Unwrap,
  /// `try_unwrap`: `try_unwrap_v(self)`, `try_unwrap_v_ref(&self)` and
  /// `try_unwrap_v_mut(&mut self)`.
  TryUnwrap,
}

impl VariantFamily {
  /// Every variant family, in the order of the attribute's words.
  pub const ALL: [Self; 3] = [Self::Is, Self::Unwrap, Self::TryUnwrap];

  /// Returns the word of the family, as the attribute spells it.
  pub const fn word(self) -> &'static str {
    match self {
      Self::Is => "is",
      Self::Unwrap => "unwrap",
      Self::TryUnwrap => "try_unwrap",
    }
  }
}

/// A row of the `seq` table: the methods that a `seq` field gets beside its ordinary families.
///
/// Fifteen keys are here; `take` ([`Family::Take`], on by default) and `replace`
/// ([`Family::Replace`], opt-in) are type-blind families also accepted as keys of `seq(...)`. On a
/// field `seq(take = false)` is `skip(take)` and `seq(replace)` adds `replace_<stem>`; at type
/// level `take` and `replace` set those defaults for the `seq` fields
/// ([`SeqTable::take`](crate::SeqTable::take), [`SeqTable::replace`](crate::SeqTable::replace)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SeqKey {
  /// `len`: `items_len(&self) -> usize`.
  Len,
  /// `is_empty`: `items_is_empty(&self) -> bool`.
  IsEmpty,
  /// `at`: `items_at(&self, i)`, or `tag_at` with a singular.
  At,
  /// `at_mut`: `items_at_mut(&mut self, i)`, or `tag_at_mut` with a singular.
  AtMut,
  /// `contains`: `items_contains(&self, v)`, or `contains_tag`.
  Contains,
  /// `iter`: `items_iter(&self)`.
  Iter,
  /// `iter_mut`: `items_iter_mut(&mut self)`.
  IterMut,
  /// `push`: `items_push(&mut self, v)`, or `push_tag`.
  Push,
  /// `with`: the append builder `with_tag(self, v)`, which exists only with a singular.
  With,
  /// `extend`: `items_extend(&mut self, it)`.
  Extend,
  /// `insert`: `items_insert(&mut self, i, v)`, or `insert_tag`.
  Insert,
  /// `remove`: `items_remove(&mut self, i)`, or `remove_tag`.
  Remove,
  /// `pop`: `items_pop(&mut self)`, or `pop_tag`.
  Pop,
  /// `retain`: `items_retain(&mut self, f)`.
  Retain,
  /// `truncate`: `items_truncate(&mut self, len)`.
  Truncate,
}

impl SeqKey {
  /// The number of rows.
  pub const COUNT: usize = 15;

  /// Every row, in the order of the table.
  pub const ALL: [Self; Self::COUNT] = [
    Self::Len,
    Self::IsEmpty,
    Self::At,
    Self::AtMut,
    Self::Contains,
    Self::Iter,
    Self::IterMut,
    Self::Push,
    Self::With,
    Self::Extend,
    Self::Insert,
    Self::Remove,
    Self::Pop,
    Self::Retain,
    Self::Truncate,
  ];

  /// Returns the key, as `seq(...)` spells it.
  pub const fn key(self) -> &'static str {
    match self {
      Self::Len => "len",
      Self::IsEmpty => "is_empty",
      Self::At => "at",
      Self::AtMut => "at_mut",
      Self::Contains => "contains",
      Self::Iter => "iter",
      Self::IterMut => "iter_mut",
      Self::Push => "push",
      Self::With => "with",
      Self::Extend => "extend",
      Self::Insert => "insert",
      Self::Remove => "remove",
      Self::Pop => "pop",
      Self::Retain => "retain",
      Self::Truncate => "truncate",
    }
  }

  /// Returns the position of the row in [`SeqKey::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `seq` word switches the row on.
  ///
  /// The mutators are on: `push`, `with`, `extend`, `insert`, `remove`, `pop`, `retain` and
  /// `truncate`. The seven reads (`len`, `is_empty`, `at`, `at_mut`, `contains`, `iter` and
  /// `iter_mut`) are opt-in, since they repeat what `x()` and `x_mut()` give.
  pub const fn on_by_default(self) -> bool {
    !matches!(
      self,
      Self::Len
        | Self::IsEmpty
        | Self::At
        | Self::AtMut
        | Self::Contains
        | Self::Iter
        | Self::IterMut
    )
  }

  /// Returns whether the row exists only with a singular, `seq(item = …)`: the append builder.
  pub const fn needs_singular(self) -> bool {
    matches!(self, Self::With)
  }

  /// Returns whether the row's method is named after the singular when the field has one.
  pub const fn named_by_singular(self) -> bool {
    matches!(
      self,
      Self::Push
        | Self::Pop
        | Self::Insert
        | Self::Remove
        | Self::Contains
        | Self::At
        | Self::AtMut
        | Self::With
    )
  }

  /// Returns whether the row's method returns `&mut Self`: `push`, `extend`, `insert`, `retain`
  /// and `truncate`.
  pub const fn returns_mut_self(self) -> bool {
    matches!(
      self,
      Self::Push | Self::Extend | Self::Insert | Self::Retain | Self::Truncate
    )
  }

  /// Returns the name of the row's method for a field whose stem is `stem`, with the singular
  /// `singular` if `seq(item = …)` gives one.
  ///
  /// Without a singular every row is `<stem>_<key>`, as in `items_push`. With one, the singular
  /// slots take it: `push_tag`, `pop_tag`, `insert_tag`, `remove_tag`, `contains_tag`,
  /// `tag_at`, `tag_at_mut` and the append builder `with_tag`; the other rows stay
  /// `<stem>_<key>`. The append builder has no name without a singular, so it returns `None`.
  pub fn method_name(self, stem: &str, singular: Option<&str>) -> Option<String> {
    match singular {
      Some(one) if self.named_by_singular() => Some(match self {
        Self::At | Self::AtMut => format!("{one}_{}", self.key()),
        _ => format!("{}_{one}", self.key()),
      }),
      None if self.needs_singular() => None,
      _ => Some(format!("{stem}_{}", self.key())),
    }
  }
}

/// A row of the `map` table: the methods that a `map` field gets beside its ordinary families.
///
/// Ten keys are here; `take` ([`Family::Take`], on by default) and `replace`
/// ([`Family::Replace`], opt-in) are type-blind families also accepted as keys of `map(...)`. On a
/// field `map(take = false)` is `skip(take)` and `map(replace)` adds `replace_<stem>`; at type
/// level `take` and `replace` set those defaults for the `map` fields
/// ([`MapTable::take`](crate::MapTable::take), [`MapTable::replace`](crate::MapTable::replace)).
///
/// It is a row, and not a key, since a map has keys of its own. The names below are those of a
/// field `scores`, with the singular `score` where given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MapRow {
  /// `len`: `scores_len(&self) -> usize`.
  Len,
  /// `is_empty`: `scores_is_empty(&self) -> bool`.
  IsEmpty,
  /// `get`: `scores_get(&self, key)`, or `get_score` with a singular.
  Get,
  /// `get_mut`: `scores_get_mut(&mut self, key)`, or `get_score_mut`.
  GetMut,
  /// `contains_key`: `scores_contains_key(&self, key)`, or `contains_score`.
  ContainsKey,
  /// `insert`: `scores_insert(&mut self, key, value)`, or `insert_score`.
  Insert,
  /// `with`: the append builder `with_score(self, key, value)`, which exists only with a singular.
  With,
  /// `extend`: `scores_extend(&mut self, iter)`.
  Extend,
  /// `remove`: `scores_remove(&mut self, key)`, or `remove_score`.
  Remove,
  /// `retain`: `scores_retain(&mut self, f)`.
  Retain,
}

impl MapRow {
  /// Every row, in the order of the table.
  ///
  /// It is a slice, so that a row added later changes no type.
  pub const ALL: &'static [Self] = &[
    Self::Len,
    Self::IsEmpty,
    Self::Get,
    Self::GetMut,
    Self::ContainsKey,
    Self::Insert,
    Self::With,
    Self::Extend,
    Self::Remove,
    Self::Retain,
  ];

  /// Returns the key, as `map(...)` spells it.
  pub const fn key(self) -> &'static str {
    match self {
      Self::Len => "len",
      Self::IsEmpty => "is_empty",
      Self::Get => "get",
      Self::GetMut => "get_mut",
      Self::ContainsKey => "contains_key",
      Self::Insert => "insert",
      Self::With => "with",
      Self::Extend => "extend",
      Self::Remove => "remove",
      Self::Retain => "retain",
    }
  }

  /// Returns the position of the row in [`MapRow::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `map` word switches the row on.
  ///
  /// The mutators are on: `insert`, `with`, `extend`, `remove` and `retain`. The five reads
  /// (`len`, `is_empty`, `get`, `get_mut` and `contains_key`) are opt-in, since they repeat what
  /// `x()` and `x_ref_mut()` give.
  pub const fn on_by_default(self) -> bool {
    matches!(
      self,
      Self::Insert | Self::With | Self::Extend | Self::Remove | Self::Retain
    )
  }

  /// Returns whether the row exists only with a singular, `map(item = …)`: the append builder.
  pub const fn needs_singular(self) -> bool {
    matches!(self, Self::With)
  }

  /// Returns whether the row's method is named after the singular when the field has one.
  pub const fn named_by_singular(self) -> bool {
    matches!(
      self,
      Self::Get | Self::GetMut | Self::ContainsKey | Self::Insert | Self::With | Self::Remove
    )
  }

  /// Returns whether the row's method returns `&mut Self`: `extend` and `retain`. `insert` and
  /// `remove` return the value they take out, as the map's own methods do.
  pub const fn returns_mut_self(self) -> bool {
    matches!(self, Self::Extend | Self::Retain)
  }

  /// Returns the name of the row's method for a field whose stem is `stem`, with the singular
  /// `singular` if `map(item = …)` gives one.
  ///
  /// Without a singular every row is `<stem>_<key>`, as in `scores_insert`. With one, the singular
  /// slots take it: `get_score`, `get_score_mut`, `contains_score`, `insert_score`,
  /// `remove_score` and the append builder `with_score`; the other rows stay `<stem>_<key>`. The
  /// append builder has no name without a singular, so it returns `None`.
  pub fn method_name(self, stem: &str, singular: Option<&str>) -> Option<String> {
    match singular {
      Some(one) if self.named_by_singular() => Some(match self {
        Self::GetMut => format!("get_{one}_mut"),
        Self::ContainsKey => format!("contains_{one}"),
        _ => format!("{}_{one}", self.key()),
      }),
      None if self.needs_singular() => None,
      _ => Some(format!("{stem}_{}", self.key())),
    }
  }
}

/// A row of the `set` table: the methods that a `set` field gets beside its ordinary families.
///
/// Eight keys are here; `take` ([`Family::Take`], on by default) and `replace`
/// ([`Family::Replace`], opt-in) are type-blind families also accepted as keys of `set(...)`.
/// On a field `set(take = false)` is `skip(take)` and `set(replace)` adds `replace_<stem>`; at
/// type level `take` and `replace` set those defaults for the `set` fields
/// ([`SetTable::take`](crate::SetTable::take), [`SetTable::replace`](crate::SetTable::replace)).
///
/// The names below are those of a field `tags`, with the singular `tag` where given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SetRow {
  /// `len`: `tags_len(&self) -> usize`.
  Len,
  /// `is_empty`: `tags_is_empty(&self) -> bool`.
  IsEmpty,
  /// `contains`: `tags_contains(&self, member)`, or `contains_tag` with a singular.
  Contains,
  /// `insert`: `tags_insert(&mut self, member)`, or `insert_tag`.
  Insert,
  /// `with`: the append builder `with_tag(self, member)`, which exists only with a singular.
  With,
  /// `extend`: `tags_extend(&mut self, iter)`.
  Extend,
  /// `remove`: `tags_remove(&mut self, member)`, or `remove_tag`.
  Remove,
  /// `retain`: `tags_retain(&mut self, f)`.
  Retain,
}

impl SetRow {
  /// Every row, in the order of the table.
  ///
  /// It is a slice, so that a row added later changes no type.
  pub const ALL: &'static [Self] = &[
    Self::Len,
    Self::IsEmpty,
    Self::Contains,
    Self::Insert,
    Self::With,
    Self::Extend,
    Self::Remove,
    Self::Retain,
  ];

  /// Returns the key, as `set(...)` spells it.
  pub const fn key(self) -> &'static str {
    match self {
      Self::Len => "len",
      Self::IsEmpty => "is_empty",
      Self::Contains => "contains",
      Self::Insert => "insert",
      Self::With => "with",
      Self::Extend => "extend",
      Self::Remove => "remove",
      Self::Retain => "retain",
    }
  }

  /// Returns the position of the row in [`SetRow::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `set` word switches the row on.
  ///
  /// The mutators are on: `insert`, `with`, `extend`, `remove` and `retain`. The three reads
  /// (`len`, `is_empty` and `contains`) are opt-in, since they repeat what `x()` gives.
  pub const fn on_by_default(self) -> bool {
    matches!(
      self,
      Self::Insert | Self::With | Self::Extend | Self::Remove | Self::Retain
    )
  }

  /// Returns whether the row exists only with a singular, `set(item = …)`: the append builder.
  pub const fn needs_singular(self) -> bool {
    matches!(self, Self::With)
  }

  /// Returns whether the row's method is named after the singular when the field has one.
  pub const fn named_by_singular(self) -> bool {
    matches!(
      self,
      Self::Contains | Self::Insert | Self::With | Self::Remove
    )
  }

  /// Returns whether the row's method returns `&mut Self`: `extend` and `retain`. `insert` and
  /// `remove` return whether they changed the set, as the set's own methods do.
  pub const fn returns_mut_self(self) -> bool {
    matches!(self, Self::Extend | Self::Retain)
  }

  /// Returns the name of the row's method for a field whose stem is `stem`, with the singular
  /// `singular` if `set(item = …)` gives one.
  ///
  /// Without a singular every row is `<stem>_<key>`, as in `tags_insert`. With one, the singular
  /// slots take it: `contains_tag`, `insert_tag`, `remove_tag` and the append builder `with_tag`;
  /// the other rows stay `<stem>_<key>`. The append builder has no name without a singular, so it
  /// returns `None`.
  pub fn method_name(self, stem: &str, singular: Option<&str>) -> Option<String> {
    match singular {
      Some(one) if self.named_by_singular() => Some(format!("{}_{one}", self.key())),
      None if self.needs_singular() => None,
      _ => Some(format!("{stem}_{}", self.key())),
    }
  }
}

/// A row of the `optional(seq)` table: the accessors exclusive to an optional sequence
/// (`vitrina::OptionalSequence`).
///
/// The nine read rows (`map`, `map_or`, `map_or_else`, `is_some_and`, `is_none_or`, `map_into`,
/// `or_empty`, `as_deref` and `is_none_or_empty`) are on by default; the seven mutating rows
/// (`map_mut`, `map_each`, `as_deref_mut`, `or_insert_default`, `or_insert_with`, `replace` and
/// `set_none`) are opt-in.
///
/// The names below are those of a field `tags`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OptionalSeqRow {
  /// `map`: `tags_map(&self, f) -> Option<R>`.
  Map,
  /// `map_or`: `tags_map_or(&self, default, f) -> R`.
  MapOr,
  /// `map_or_else`: `tags_map_or_else(&self, default, f) -> R`.
  MapOrElse,
  /// `is_some_and`: `tags_is_some_and(&self, f) -> bool`.
  IsSomeAnd,
  /// `is_none_or`: `tags_is_none_or(&self, f) -> bool`.
  IsNoneOr,
  /// `map_mut`: `tags_map_mut(&mut self, f) -> Option<R>`.
  MapMut,
  /// `map_each`: `tags_map_each(&mut self, f) -> &mut Self`.
  MapEach,
  /// `map_into`: `tags_map_into(&self, f) -> Option<B>`.
  MapInto,
  /// `or_empty`: `tags_or_empty(&self) -> &[Item]`.
  OrEmpty,
  /// `as_deref`: `tags_as_deref(&self) -> Option<&[Item]>`.
  AsDeref,
  /// `as_deref_mut`: `tags_as_deref_mut(&mut self) -> Option<&mut [Item]>`.
  AsDerefMut,
  /// `or_insert_default`: `tags_or_insert_default(&mut self) -> &mut Collection`.
  OrInsertDefault,
  /// `or_insert_with`: `tags_or_insert_with(&mut self, f) -> &mut Collection`.
  OrInsertWith,
  /// `is_none_or_empty`: `tags_is_none_or_empty(&self) -> bool`.
  IsNoneOrEmpty,
  /// `replace`: `tags_replace(&mut self, new) -> Option<Collection>` (wraps `new` in `Some`;
  /// distinct from the type-blind `replace` family's `replace_tags(&mut self, value: Option<Collection>) -> Option<Collection>`).
  Replace,
  /// `set_none`: `tags_set_none(&mut self) -> &mut Self`.
  SetNone,
}

impl OptionalSeqRow {
  /// Every row, in the order of the table.
  ///
  /// It is a slice, so that a row added later changes no type.
  pub const ALL: &'static [Self] = &[
    Self::Map,
    Self::MapOr,
    Self::MapOrElse,
    Self::IsSomeAnd,
    Self::IsNoneOr,
    Self::MapMut,
    Self::MapEach,
    Self::MapInto,
    Self::OrEmpty,
    Self::AsDeref,
    Self::AsDerefMut,
    Self::OrInsertDefault,
    Self::OrInsertWith,
    Self::IsNoneOrEmpty,
    Self::Replace,
    Self::SetNone,
  ];

  /// Returns the key, as `optional(seq(...))` spells it.
  pub const fn key(self) -> &'static str {
    match self {
      Self::Map => "map",
      Self::MapOr => "map_or",
      Self::MapOrElse => "map_or_else",
      Self::IsSomeAnd => "is_some_and",
      Self::IsNoneOr => "is_none_or",
      Self::MapMut => "map_mut",
      Self::MapEach => "map_each",
      Self::MapInto => "map_into",
      Self::OrEmpty => "or_empty",
      Self::AsDeref => "as_deref",
      Self::AsDerefMut => "as_deref_mut",
      Self::OrInsertDefault => "or_insert_default",
      Self::OrInsertWith => "or_insert_with",
      Self::IsNoneOrEmpty => "is_none_or_empty",
      Self::Replace => "replace",
      Self::SetNone => "set_none",
    }
  }

  /// Returns the position of the row in [`OptionalSeqRow::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `optional(seq)` word switches the row on.
  ///
  /// The nine read rows are on by default; the seven mutating rows are opt-in.
  pub const fn on_by_default(self) -> bool {
    matches!(
      self,
      Self::Map
        | Self::MapOr
        | Self::MapOrElse
        | Self::IsSomeAnd
        | Self::IsNoneOr
        | Self::MapInto
        | Self::OrEmpty
        | Self::AsDeref
        | Self::IsNoneOrEmpty
    )
  }

  /// Returns whether the row's method returns `&mut Self`: `map_each` and `set_none`.
  pub const fn returns_mut_self(self) -> bool {
    matches!(self, Self::MapEach | Self::SetNone)
  }

  /// Returns the name of the row's method for a field whose stem is `stem`: `<stem>_<key>`.
  pub fn method_name(self, stem: &str) -> String {
    format!("{stem}_{}", self.key())
  }
}

/// A row of the `optional(map)` table: the accessors exclusive to an optional map
/// (`vitrina::OptionalMapping`).
///
/// The eight read rows (`map`, `map_or`, `map_or_else`, `is_some_and`, `is_none_or`, `map_into`,
/// `as_deref` and `is_none_or_empty`) are on by default; the seven mutating rows (`map_mut`,
/// `map_each`, `as_deref_mut`, `or_insert_default`, `or_insert_with`, `replace` and `set_none`)
/// are opt-in.
///
/// The names below are those of a field `scores`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OptionalMapRow {
  /// `map`: `scores_map(&self, f) -> Option<R>`.
  Map,
  /// `map_or`: `scores_map_or(&self, default, f) -> R`.
  MapOr,
  /// `map_or_else`: `scores_map_or_else(&self, default, f) -> R`.
  MapOrElse,
  /// `is_some_and`: `scores_is_some_and(&self, f) -> bool`.
  IsSomeAnd,
  /// `is_none_or`: `scores_is_none_or(&self, f) -> bool`.
  IsNoneOr,
  /// `map_mut`: `scores_map_mut(&mut self, f) -> Option<R>`.
  MapMut,
  /// `map_each`: `scores_map_each(&mut self, f) -> &mut Self`.
  MapEach,
  /// `map_into`: `scores_map_into(&self, f) -> Option<B>`.
  MapInto,
  /// `as_deref`: `scores_as_deref(&self) -> Option<&Collection>`.
  AsDeref,
  /// `as_deref_mut`: `scores_as_deref_mut(&mut self) -> Option<&mut Collection>`.
  AsDerefMut,
  /// `or_insert_default`: `scores_or_insert_default(&mut self) -> &mut Collection`.
  OrInsertDefault,
  /// `or_insert_with`: `scores_or_insert_with(&mut self, f) -> &mut Collection`.
  OrInsertWith,
  /// `is_none_or_empty`: `scores_is_none_or_empty(&self) -> bool`.
  IsNoneOrEmpty,
  /// `replace`: `scores_replace(&mut self, new) -> Option<Collection>` (wraps `new` in `Some`;
  /// distinct from the type-blind `replace` family's `replace_scores(&mut self, value: Option<Collection>) -> Option<Collection>`).
  Replace,
  /// `set_none`: `scores_set_none(&mut self) -> &mut Self`.
  SetNone,
}

impl OptionalMapRow {
  /// Every row, in the order of the table.
  ///
  /// It is a slice, so that a row added later changes no type.
  pub const ALL: &'static [Self] = &[
    Self::Map,
    Self::MapOr,
    Self::MapOrElse,
    Self::IsSomeAnd,
    Self::IsNoneOr,
    Self::MapMut,
    Self::MapEach,
    Self::MapInto,
    Self::AsDeref,
    Self::AsDerefMut,
    Self::OrInsertDefault,
    Self::OrInsertWith,
    Self::IsNoneOrEmpty,
    Self::Replace,
    Self::SetNone,
  ];

  /// Returns the key, as `optional(map(...))` spells it.
  pub const fn key(self) -> &'static str {
    match self {
      Self::Map => "map",
      Self::MapOr => "map_or",
      Self::MapOrElse => "map_or_else",
      Self::IsSomeAnd => "is_some_and",
      Self::IsNoneOr => "is_none_or",
      Self::MapMut => "map_mut",
      Self::MapEach => "map_each",
      Self::MapInto => "map_into",
      Self::AsDeref => "as_deref",
      Self::AsDerefMut => "as_deref_mut",
      Self::OrInsertDefault => "or_insert_default",
      Self::OrInsertWith => "or_insert_with",
      Self::IsNoneOrEmpty => "is_none_or_empty",
      Self::Replace => "replace",
      Self::SetNone => "set_none",
    }
  }

  /// Returns the position of the row in [`OptionalMapRow::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `optional(map)` word switches the row on.
  ///
  /// The eight read rows are on by default; the seven mutating rows are opt-in.
  pub const fn on_by_default(self) -> bool {
    matches!(
      self,
      Self::Map
        | Self::MapOr
        | Self::MapOrElse
        | Self::IsSomeAnd
        | Self::IsNoneOr
        | Self::MapInto
        | Self::AsDeref
        | Self::IsNoneOrEmpty
    )
  }

  /// Returns whether the row's method returns `&mut Self`: `map_each` and `set_none`.
  pub const fn returns_mut_self(self) -> bool {
    matches!(self, Self::MapEach | Self::SetNone)
  }

  /// Returns the name of the row's method for a field whose stem is `stem`: `<stem>_<key>`.
  pub fn method_name(self, stem: &str) -> String {
    format!("{stem}_{}", self.key())
  }
}

/// A row of the `optional(set)` table: the accessors exclusive to an optional set
/// (`vitrina::OptionalSet`).
///
/// The eight read rows (`map`, `map_or`, `map_or_else`, `is_some_and`, `is_none_or`, `map_into`,
/// `as_deref` and `is_none_or_empty`) are on by default; the six mutating rows (`map_mut`,
/// `as_deref_mut`, `or_insert_default`, `or_insert_with`, `replace` and `set_none`) are opt-in.
///
/// The names below are those of a field `tags`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OptionalSetRow {
  /// `map`: `tags_map(&self, f) -> Option<R>`.
  Map,
  /// `map_or`: `tags_map_or(&self, default, f) -> R`.
  MapOr,
  /// `map_or_else`: `tags_map_or_else(&self, default, f) -> R`.
  MapOrElse,
  /// `is_some_and`: `tags_is_some_and(&self, f) -> bool`.
  IsSomeAnd,
  /// `is_none_or`: `tags_is_none_or(&self, f) -> bool`.
  IsNoneOr,
  /// `map_mut`: `tags_map_mut(&mut self, f) -> Option<R>`.
  MapMut,
  /// `map_into`: `tags_map_into(&self, f) -> Option<B>`.
  MapInto,
  /// `as_deref`: `tags_as_deref(&self) -> Option<&Collection>`.
  AsDeref,
  /// `as_deref_mut`: `tags_as_deref_mut(&mut self) -> Option<&mut Collection>`.
  AsDerefMut,
  /// `or_insert_default`: `tags_or_insert_default(&mut self) -> &mut Collection`.
  OrInsertDefault,
  /// `or_insert_with`: `tags_or_insert_with(&mut self, f) -> &mut Collection`.
  OrInsertWith,
  /// `is_none_or_empty`: `tags_is_none_or_empty(&self) -> bool`.
  IsNoneOrEmpty,
  /// `replace`: `tags_replace(&mut self, new) -> Option<Collection>` (wraps `new` in `Some`;
  /// distinct from the type-blind `replace` family's `replace_tags(&mut self, value: Option<Collection>) -> Option<Collection>`).
  Replace,
  /// `set_none`: `tags_set_none(&mut self) -> &mut Self`.
  SetNone,
}

impl OptionalSetRow {
  /// Every row, in the order of the table.
  ///
  /// It is a slice, so that a row added later changes no type.
  pub const ALL: &'static [Self] = &[
    Self::Map,
    Self::MapOr,
    Self::MapOrElse,
    Self::IsSomeAnd,
    Self::IsNoneOr,
    Self::MapMut,
    Self::MapInto,
    Self::AsDeref,
    Self::AsDerefMut,
    Self::OrInsertDefault,
    Self::OrInsertWith,
    Self::IsNoneOrEmpty,
    Self::Replace,
    Self::SetNone,
  ];

  /// Returns the key, as `optional(set(...))` spells it.
  pub const fn key(self) -> &'static str {
    match self {
      Self::Map => "map",
      Self::MapOr => "map_or",
      Self::MapOrElse => "map_or_else",
      Self::IsSomeAnd => "is_some_and",
      Self::IsNoneOr => "is_none_or",
      Self::MapMut => "map_mut",
      Self::MapInto => "map_into",
      Self::AsDeref => "as_deref",
      Self::AsDerefMut => "as_deref_mut",
      Self::OrInsertDefault => "or_insert_default",
      Self::OrInsertWith => "or_insert_with",
      Self::IsNoneOrEmpty => "is_none_or_empty",
      Self::Replace => "replace",
      Self::SetNone => "set_none",
    }
  }

  /// Returns the position of the row in [`OptionalSetRow::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `optional(set)` word switches the row on.
  ///
  /// The eight read rows are on by default; the six mutating rows are opt-in.
  pub const fn on_by_default(self) -> bool {
    matches!(
      self,
      Self::Map
        | Self::MapOr
        | Self::MapOrElse
        | Self::IsSomeAnd
        | Self::IsNoneOr
        | Self::MapInto
        | Self::AsDeref
        | Self::IsNoneOrEmpty
    )
  }

  /// Returns whether the row's method returns `&mut Self`: `set_none`.
  pub const fn returns_mut_self(self) -> bool {
    matches!(self, Self::SetNone)
  }

  /// Returns the name of the row's method for a field whose stem is `stem`: `<stem>_<key>`.
  pub fn method_name(self, stem: &str) -> String {
    format!("{stem}_{}", self.key())
  }
}

/// A shape word: what a field states about its type, since nothing is read from its spelling.
///
/// The three columns of what a word does are [`needed_by`](ShapeWord::needed_by),
/// [`changes`](ShapeWord::changes) and [`switches_on`](ShapeWord::switches_on). A family that a
/// word switches on merges like any other, so a type-level `skip(...)` reaches it. A field has one
/// primary shape (`optional`, `seq`, `map` or `set`), and may pair it with its matching optional-
/// collection table (`optional(seq)`, `optional(map)` or `optional(set)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShapeWord {
  /// `optional`: the field is an `Option`, whose inner type comes from `vitrina::Optional`.
  Optional,
  /// `seq`: the field is a `vitrina::Sequence`, whose element type comes from that trait.
  Seq,
  /// `map`: the field is a `vitrina::Mapping`, whose key and value types come from that trait.
  Map,
  /// `set`: the field is a `vitrina::Set`, whose member type comes from that trait.
  Set,
  /// `optional(seq)`: the field is a `vitrina::OptionalSequence`.
  OptionalSeq,
  /// `optional(map)`: the field is a `vitrina::OptionalMapping`.
  OptionalMap,
  /// `optional(set)`: the field is a `vitrina::OptionalSet`.
  OptionalSet,
}

impl ShapeWord {
  /// Every shape word.
  ///
  /// It is a slice, so that a word added later changes no type.
  pub const WORDS: &'static [Self] = &[
    Self::Optional,
    Self::Seq,
    Self::Map,
    Self::Set,
    Self::OptionalSeq,
    Self::OptionalMap,
    Self::OptionalSet,
  ];

  /// Returns the word, as the attribute spells it.
  pub const fn word(self) -> &'static str {
    match self {
      Self::Optional => "optional",
      Self::Seq => "seq",
      Self::Map => "map",
      Self::Set => "set",
      Self::OptionalSeq => "optional(seq)",
      Self::OptionalMap => "optional(map)",
      Self::OptionalSet => "optional(set)",
    }
  }

  /// Returns the parameterized table spelling for diagnostics (e.g. `seq(...)`,
  /// `optional(seq(...))`).
  pub const fn table_spelling(self) -> &'static str {
    match self {
      Self::Optional => "optional",
      Self::Seq => "seq(...)",
      Self::Map => "map(...)",
      Self::Set => "set(...)",
      Self::OptionalSeq => "optional(seq(...))",
      Self::OptionalMap => "optional(map(...))",
      Self::OptionalSet => "optional(set(...))",
    }
  }

  /// Returns the families that need the word: on a field without it, an entry or skip of one of
  /// them is refused.
  ///
  /// Computed from [`Family::needs`] so the forward and reverse tables cannot disagree.
  pub const fn needed_by(self) -> &'static [Family] {
    macro_rules! needed_slice {
      ($word:expr) => {{
        const N: usize = count_needed_by($word);
        const SLICE: [Family; N] = families_needed_by::<N>($word);
        &SLICE
      }};
    }
    match self {
      Self::Optional => needed_slice!(ShapeWord::Optional),
      Self::Seq => needed_slice!(ShapeWord::Seq),
      Self::Map => needed_slice!(ShapeWord::Map),
      Self::Set => needed_slice!(ShapeWord::Set),
      Self::OptionalSeq => needed_slice!(ShapeWord::OptionalSeq),
      Self::OptionalMap => needed_slice!(ShapeWord::OptionalMap),
      Self::OptionalSet => needed_slice!(ShapeWord::OptionalSet),
    }
  }

  /// Returns the families whose method changes under the word.
  ///
  /// `optional`: `setter` and `with` take the inner type and wrap it in `Some`, and `clear` and
  /// `without` assign `None`, const where the old value has no drop glue. `seq`: `clear` and
  /// `without` truncate the list to length 0. `map` and `set`: `clear` and `without` call
  /// `Mapping::clear` and `Set::clear`. `optional(seq)`, `optional(map)` and `optional(set)`
  /// change no ordinary family.
  pub const fn changes(self) -> &'static [Family] {
    match self {
      Self::Optional => &[Family::Setter, Family::With, Family::Clear, Family::Without],
      Self::Seq | Self::Map | Self::Set => &[Family::Clear, Family::Without],
      Self::OptionalSeq | Self::OptionalMap | Self::OptionalSet => &[],
    }
  }

  /// Returns the families that the word switches on, each of which can be switched off.
  ///
  /// `optional`: the const storage role `x_ref()`, through `Option::as_ref`, and nothing else
  /// (`ref_mut` stays opt-in). `seq`, `map` and `set`: the rows of the word's table that are on
  /// by default (the append builder only with a singular) and `take`. `optional(seq)`,
  /// `optional(map)` and `optional(set)`: the read rows of the word's table.
  pub const fn switches_on(self) -> &'static [Family] {
    match self {
      Self::Optional => &[Family::Ref],
      Self::Seq => &[
        Family::Seq(SeqKey::Push),
        Family::Seq(SeqKey::With),
        Family::Seq(SeqKey::Extend),
        Family::Seq(SeqKey::Insert),
        Family::Seq(SeqKey::Remove),
        Family::Seq(SeqKey::Pop),
        Family::Seq(SeqKey::Retain),
        Family::Seq(SeqKey::Truncate),
        Family::Take,
      ],
      Self::Map => &[
        Family::Map(MapRow::Insert),
        Family::Map(MapRow::With),
        Family::Map(MapRow::Extend),
        Family::Map(MapRow::Remove),
        Family::Map(MapRow::Retain),
        Family::Take,
      ],
      Self::Set => &[
        Family::Set(SetRow::Insert),
        Family::Set(SetRow::With),
        Family::Set(SetRow::Extend),
        Family::Set(SetRow::Remove),
        Family::Set(SetRow::Retain),
        Family::Take,
      ],
      Self::OptionalSeq => &[
        Family::OptionalSeq(OptionalSeqRow::Map),
        Family::OptionalSeq(OptionalSeqRow::MapOr),
        Family::OptionalSeq(OptionalSeqRow::MapOrElse),
        Family::OptionalSeq(OptionalSeqRow::IsSomeAnd),
        Family::OptionalSeq(OptionalSeqRow::IsNoneOr),
        Family::OptionalSeq(OptionalSeqRow::MapInto),
        Family::OptionalSeq(OptionalSeqRow::OrEmpty),
        Family::OptionalSeq(OptionalSeqRow::AsDeref),
        Family::OptionalSeq(OptionalSeqRow::IsNoneOrEmpty),
      ],
      Self::OptionalMap => &[
        Family::OptionalMap(OptionalMapRow::Map),
        Family::OptionalMap(OptionalMapRow::MapOr),
        Family::OptionalMap(OptionalMapRow::MapOrElse),
        Family::OptionalMap(OptionalMapRow::IsSomeAnd),
        Family::OptionalMap(OptionalMapRow::IsNoneOr),
        Family::OptionalMap(OptionalMapRow::MapInto),
        Family::OptionalMap(OptionalMapRow::AsDeref),
        Family::OptionalMap(OptionalMapRow::IsNoneOrEmpty),
      ],
      Self::OptionalSet => &[
        Family::OptionalSet(OptionalSetRow::Map),
        Family::OptionalSet(OptionalSetRow::MapOr),
        Family::OptionalSet(OptionalSetRow::MapOrElse),
        Family::OptionalSet(OptionalSetRow::IsSomeAnd),
        Family::OptionalSet(OptionalSetRow::IsNoneOr),
        Family::OptionalSet(OptionalSetRow::MapInto),
        Family::OptionalSet(OptionalSetRow::AsDeref),
        Family::OptionalSet(OptionalSetRow::IsNoneOrEmpty),
      ],
    }
  }
}

const ALL_FAMILIES_LEN: usize = Family::ALL_WORDS.len()
  + 4
  + SeqKey::ALL.len()
  + 2
  + MapRow::ALL.len()
  + 2
  + SetRow::ALL.len()
  + 2
  + OptionalSeqRow::ALL.len()
  + OptionalMapRow::ALL.len()
  + OptionalSetRow::ALL.len();

const ALL_FAMILIES: [Family; ALL_FAMILIES_LEN] = {
  let mut out = [Family::Get; ALL_FAMILIES_LEN];
  let mut dst = 0;
  let mut i = 0;
  while i < Family::ALL_WORDS.len() {
    out[dst] = Family::ALL_WORDS[i];
    dst += 1;
    i += 1;
  }
  out[dst] = Family::OptionalRef;
  dst += 1;
  out[dst] = Family::OptionalRefMut;
  dst += 1;
  out[dst] = Family::OptionalTake;
  dst += 1;
  out[dst] = Family::OptionalReplace;
  dst += 1;
  i = 0;
  while i < SeqKey::ALL.len() {
    out[dst] = Family::Seq(SeqKey::ALL[i]);
    dst += 1;
    i += 1;
  }
  out[dst] = Family::SeqTake;
  dst += 1;
  out[dst] = Family::SeqReplace;
  dst += 1;
  i = 0;
  while i < MapRow::ALL.len() {
    out[dst] = Family::Map(MapRow::ALL[i]);
    dst += 1;
    i += 1;
  }
  out[dst] = Family::MapTake;
  dst += 1;
  out[dst] = Family::MapReplace;
  dst += 1;
  i = 0;
  while i < SetRow::ALL.len() {
    out[dst] = Family::Set(SetRow::ALL[i]);
    dst += 1;
    i += 1;
  }
  out[dst] = Family::SetTake;
  dst += 1;
  out[dst] = Family::SetReplace;
  dst += 1;
  i = 0;
  while i < OptionalSeqRow::ALL.len() {
    out[dst] = Family::OptionalSeq(OptionalSeqRow::ALL[i]);
    dst += 1;
    i += 1;
  }
  i = 0;
  while i < OptionalMapRow::ALL.len() {
    out[dst] = Family::OptionalMap(OptionalMapRow::ALL[i]);
    dst += 1;
    i += 1;
  }
  i = 0;
  while i < OptionalSetRow::ALL.len() {
    out[dst] = Family::OptionalSet(OptionalSetRow::ALL[i]);
    dst += 1;
    i += 1;
  }
  assert!(dst == ALL_FAMILIES_LEN);
  out
};

const fn same_shape_word(a: ShapeWord, b: ShapeWord) -> bool {
  matches!(
    (a, b),
    (ShapeWord::Optional, ShapeWord::Optional)
      | (ShapeWord::Seq, ShapeWord::Seq)
      | (ShapeWord::Map, ShapeWord::Map)
      | (ShapeWord::Set, ShapeWord::Set)
      | (ShapeWord::OptionalSeq, ShapeWord::OptionalSeq)
      | (ShapeWord::OptionalMap, ShapeWord::OptionalMap)
      | (ShapeWord::OptionalSet, ShapeWord::OptionalSet)
  )
}

const fn count_needed_by(word: ShapeWord) -> usize {
  let mut count = 0;
  let mut i = 0;
  while i < ALL_FAMILIES.len() {
    if let Some(needed) = ALL_FAMILIES[i].needs() {
      if same_shape_word(needed, word) {
        count += 1;
      }
    }
    i += 1;
  }
  count
}

const fn families_needed_by<const N: usize>(word: ShapeWord) -> [Family; N] {
  let mut out = [Family::Get; N];
  let mut dst = 0;
  let mut i = 0;
  while i < ALL_FAMILIES.len() {
    if let Some(needed) = ALL_FAMILIES[i].needs() {
      if same_shape_word(needed, word) {
        out[dst] = ALL_FAMILIES[i];
        dst += 1;
      }
    }
    i += 1;
  }
  assert!(dst == N);
  out
}
