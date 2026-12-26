//! The method families, the rows of the collection and optional-collection tables, and the shape
//! words, with what each word does as data.

/// A method family of a field: a word of the attribute, such as `set`, or a row of a table: the
/// `vec`, `map`, `members`, `option_vec`, `option_map` or `option_members` table.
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
  /// `set`: `set_x(&mut self, v)`.
  Set,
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
  /// A row of the `vec` table.
  Vec(VecKey),
  /// A row of the `map` table.
  Map(MapRow),
  /// A row of the `members` table. The variant is named after its word, as every other is: `Set`
  /// is the setter family.
  Members(SetRow),
  /// A row of the `option_vec` table.
  OptionVec(OptionVecRow),
  /// A row of the `option_map` table.
  OptionMap(OptionMapRow),
  /// A row of the `option_members` table.
  OptionMembers(OptionSetRow),
}

impl Family {
  /// The sixteen non-table families of 0.1.0.
  ///
  /// Its type cannot grow, so it no longer lists every non-table family: [`ALL_WORDS`](Self::ALL_WORDS)
  /// does.
  #[deprecated(
    since = "0.1.5",
    note = "`Family::ALL_WORDS` lists every non-table family"
  )]
  pub const WORDS: [Self; 16] = [
    Self::Get,
    Self::Mut,
    Self::Ref,
    Self::RefMut,
    Self::Into,
    Self::Set,
    Self::With,
    Self::Clear,
    Self::Update,
    Self::MaybeSet,
    Self::MaybeWith,
    Self::Without,
    Self::Take,
    Self::Toggle,
    Self::SetIf,
    Self::WithIf,
  ];

  /// The families that are not rows of a table, in the order of the attribute's words.
  ///
  /// It is a slice, so that a family added later changes no type.
  pub const ALL_WORDS: &'static [Self] = &[
    Self::Get,
    Self::Mut,
    Self::Ref,
    Self::RefMut,
    Self::Into,
    Self::Set,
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
      Self::Set => "set",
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
      Self::Vec(key) => key.key(),
      Self::Map(row) => row.key(),
      Self::Members(row) => row.key(),
      Self::OptionVec(row) => row.key(),
      Self::OptionMap(row) => row.key(),
      Self::OptionMembers(row) => row.key(),
    }
  }

  /// Returns the shape word that the family needs, or `None` if it applies to every field.
  pub const fn needs(self) -> Option<ShapeWord> {
    match self {
      Self::MaybeSet | Self::MaybeWith => Some(ShapeWord::Option),
      Self::Vec(_) => Some(ShapeWord::Vec),
      Self::Map(_) => Some(ShapeWord::Map),
      Self::Members(_) => Some(ShapeWord::Members),
      Self::OptionVec(_) => Some(ShapeWord::OptionVec),
      Self::OptionMap(_) => Some(ShapeWord::OptionMap),
      Self::OptionMembers(_) => Some(ShapeWord::OptionMembers),
      _ => None,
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

/// A row of the `vec` table: the methods that a `vec` field gets beside its ordinary families.
///
/// Fifteen keys are here; `take` ([`Family::Take`], on by default) and `replace`
/// ([`Family::Replace`], opt-in) are type-blind families also accepted as keys of `vec(...)`. On a
/// field `vec(take = false)` is `skip(take)` and `vec(replace)` adds `replace_<stem>`; at type
/// level `take` and `replace` set those defaults for the `vec` fields
/// ([`VecTable::take`](crate::VecTable::take), [`VecTable::replace`](crate::VecTable::replace)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VecKey {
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

impl VecKey {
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

  /// Returns the key, as `vec(...)` spells it.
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

  /// Returns the position of the row in [`VecKey::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `vec` word switches the row on.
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

  /// Returns whether the row exists only with a singular, `vec(item = …)`: the append builder.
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
  /// `singular` if `vec(item = …)` gives one.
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

/// A row of the `members` table: the methods that a `members` field gets beside its ordinary
/// families.
///
/// Eight keys are here; `take` ([`Family::Take`], on by default) and `replace`
/// ([`Family::Replace`], opt-in) are type-blind families also accepted as keys of `members(...)`.
/// On a field `members(take = false)` is `skip(take)` and `members(replace)` adds
/// `replace_<stem>`; at type level `take` and `replace` set those defaults for the `members`
/// fields ([`SetTable::take`](crate::SetTable::take),
/// [`SetTable::replace`](crate::SetTable::replace)).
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

  /// Returns the key, as `members(...)` spells it.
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

  /// Returns whether the `members` word switches the row on.
  ///
  /// The mutators are on: `insert`, `with`, `extend`, `remove` and `retain`. The three reads
  /// (`len`, `is_empty` and `contains`) are opt-in, since they repeat what `x()` gives.
  pub const fn on_by_default(self) -> bool {
    matches!(
      self,
      Self::Insert | Self::With | Self::Extend | Self::Remove | Self::Retain
    )
  }

  /// Returns whether the row exists only with a singular, `members(item = …)`: the append
  /// builder.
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
  /// `singular` if `members(item = …)` gives one.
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

/// A row of the `option_vec` table: the accessors exclusive to an optional sequence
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
pub enum OptionVecRow {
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

impl OptionVecRow {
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

  /// Returns the key, as `option_vec(...)` spells it.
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

  /// Returns the position of the row in [`OptionVecRow::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `option_vec` word switches the row on.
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

/// A row of the `option_map` table: the accessors exclusive to an optional map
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
pub enum OptionMapRow {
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

impl OptionMapRow {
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

  /// Returns the key, as `option_map(...)` spells it.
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

  /// Returns the position of the row in [`OptionMapRow::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `option_map` word switches the row on.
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

/// A row of the `option_members` table: the accessors exclusive to an optional set
/// (`vitrina::OptionalSet`).
///
/// The eight read rows (`map`, `map_or`, `map_or_else`, `is_some_and`, `is_none_or`, `map_into`,
/// `as_deref` and `is_none_or_empty`) are on by default; the six mutating rows (`map_mut`,
/// `as_deref_mut`, `or_insert_default`, `or_insert_with`, `replace` and `set_none`) are opt-in.
///
/// The names below are those of a field `tags`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OptionSetRow {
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

impl OptionSetRow {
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

  /// Returns the key, as `option_members(...)` spells it.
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

  /// Returns the position of the row in [`OptionSetRow::ALL`].
  pub const fn index(self) -> usize {
    self as usize
  }

  /// Returns whether the `option_members` word switches the row on.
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
/// primary shape (`option`, `vec`, `map` or `members`), and may pair it with its matching optional-
/// collection table (`option_vec`, `option_map` or `option_members`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShapeWord {
  /// `option`: the field is an `Option`, whose inner type comes from `vitrina::Optional`.
  Option,
  /// `vec`: the field is a `vitrina::Sequence`, whose element type comes from that trait.
  Vec,
  /// `map`: the field is a `vitrina::Mapping`, whose key and value types come from that trait.
  Map,
  /// `members`: the field is a `vitrina::Set`, whose member type comes from that trait. The set
  /// shape takes this word because `set` is the setter family's.
  Members,
  /// `option_vec`: the field is a `vitrina::OptionalSequence`.
  OptionVec,
  /// `option_map`: the field is a `vitrina::OptionalMapping`.
  OptionMap,
  /// `option_members`: the field is a `vitrina::OptionalSet`.
  OptionMembers,
}

impl ShapeWord {
  /// Every shape word.
  ///
  /// It is a slice, so that a word added later changes no type.
  pub const WORDS: &'static [Self] = &[
    Self::Option,
    Self::Vec,
    Self::Map,
    Self::Members,
    Self::OptionVec,
    Self::OptionMap,
    Self::OptionMembers,
  ];

  /// The two shape words of 0.1.0.
  ///
  /// Its type cannot grow, so it no longer lists every word: [`WORDS`](ShapeWord::WORDS) does.
  #[deprecated(since = "0.1.1", note = "`ShapeWord::WORDS` lists every shape word")]
  pub const ALL: [Self; 2] = [Self::Option, Self::Vec];

  /// Returns the word, as the attribute spells it.
  pub const fn word(self) -> &'static str {
    match self {
      Self::Option => "option",
      Self::Vec => "vec",
      Self::Map => "map",
      Self::Members => "members",
      Self::OptionVec => "option_vec",
      Self::OptionMap => "option_map",
      Self::OptionMembers => "option_members",
    }
  }

  /// Returns the families that need the word: on a field without it, an entry of one of them is
  /// refused.
  ///
  /// `option`: `maybe_set` and `maybe_with`. `vec`: the fifteen rows of the `vec` table; `take`,
  /// its sixteenth key, is type-blind and needs no word. `map`, `members`, `option_vec`,
  /// `option_map` and `option_members`: the rows of their tables.
  pub const fn needed_by(self) -> &'static [Family] {
    match self {
      Self::Option => &[Family::MaybeSet, Family::MaybeWith],
      Self::Vec => &[
        Family::Vec(VecKey::Len),
        Family::Vec(VecKey::IsEmpty),
        Family::Vec(VecKey::At),
        Family::Vec(VecKey::AtMut),
        Family::Vec(VecKey::Contains),
        Family::Vec(VecKey::Iter),
        Family::Vec(VecKey::IterMut),
        Family::Vec(VecKey::Push),
        Family::Vec(VecKey::With),
        Family::Vec(VecKey::Extend),
        Family::Vec(VecKey::Insert),
        Family::Vec(VecKey::Remove),
        Family::Vec(VecKey::Pop),
        Family::Vec(VecKey::Retain),
        Family::Vec(VecKey::Truncate),
      ],
      Self::Map => &[
        Family::Map(MapRow::Len),
        Family::Map(MapRow::IsEmpty),
        Family::Map(MapRow::Get),
        Family::Map(MapRow::GetMut),
        Family::Map(MapRow::ContainsKey),
        Family::Map(MapRow::Insert),
        Family::Map(MapRow::With),
        Family::Map(MapRow::Extend),
        Family::Map(MapRow::Remove),
        Family::Map(MapRow::Retain),
      ],
      Self::Members => &[
        Family::Members(SetRow::Len),
        Family::Members(SetRow::IsEmpty),
        Family::Members(SetRow::Contains),
        Family::Members(SetRow::Insert),
        Family::Members(SetRow::With),
        Family::Members(SetRow::Extend),
        Family::Members(SetRow::Remove),
        Family::Members(SetRow::Retain),
      ],
      Self::OptionVec => &[
        Family::OptionVec(OptionVecRow::Map),
        Family::OptionVec(OptionVecRow::MapOr),
        Family::OptionVec(OptionVecRow::MapOrElse),
        Family::OptionVec(OptionVecRow::IsSomeAnd),
        Family::OptionVec(OptionVecRow::IsNoneOr),
        Family::OptionVec(OptionVecRow::MapMut),
        Family::OptionVec(OptionVecRow::MapEach),
        Family::OptionVec(OptionVecRow::MapInto),
        Family::OptionVec(OptionVecRow::OrEmpty),
        Family::OptionVec(OptionVecRow::AsDeref),
        Family::OptionVec(OptionVecRow::AsDerefMut),
        Family::OptionVec(OptionVecRow::OrInsertDefault),
        Family::OptionVec(OptionVecRow::OrInsertWith),
        Family::OptionVec(OptionVecRow::IsNoneOrEmpty),
        Family::OptionVec(OptionVecRow::Replace),
        Family::OptionVec(OptionVecRow::SetNone),
      ],
      Self::OptionMap => &[
        Family::OptionMap(OptionMapRow::Map),
        Family::OptionMap(OptionMapRow::MapOr),
        Family::OptionMap(OptionMapRow::MapOrElse),
        Family::OptionMap(OptionMapRow::IsSomeAnd),
        Family::OptionMap(OptionMapRow::IsNoneOr),
        Family::OptionMap(OptionMapRow::MapMut),
        Family::OptionMap(OptionMapRow::MapEach),
        Family::OptionMap(OptionMapRow::MapInto),
        Family::OptionMap(OptionMapRow::AsDeref),
        Family::OptionMap(OptionMapRow::AsDerefMut),
        Family::OptionMap(OptionMapRow::OrInsertDefault),
        Family::OptionMap(OptionMapRow::OrInsertWith),
        Family::OptionMap(OptionMapRow::IsNoneOrEmpty),
        Family::OptionMap(OptionMapRow::Replace),
        Family::OptionMap(OptionMapRow::SetNone),
      ],
      Self::OptionMembers => &[
        Family::OptionMembers(OptionSetRow::Map),
        Family::OptionMembers(OptionSetRow::MapOr),
        Family::OptionMembers(OptionSetRow::MapOrElse),
        Family::OptionMembers(OptionSetRow::IsSomeAnd),
        Family::OptionMembers(OptionSetRow::IsNoneOr),
        Family::OptionMembers(OptionSetRow::MapMut),
        Family::OptionMembers(OptionSetRow::MapInto),
        Family::OptionMembers(OptionSetRow::AsDeref),
        Family::OptionMembers(OptionSetRow::AsDerefMut),
        Family::OptionMembers(OptionSetRow::OrInsertDefault),
        Family::OptionMembers(OptionSetRow::OrInsertWith),
        Family::OptionMembers(OptionSetRow::IsNoneOrEmpty),
        Family::OptionMembers(OptionSetRow::Replace),
        Family::OptionMembers(OptionSetRow::SetNone),
      ],
    }
  }

  /// Returns the families whose method changes under the word.
  ///
  /// `option`: `set` and `with` take the inner type and wrap it in `Some`, and `clear` and
  /// `without` assign `None`, const where the old value has no drop glue. `vec`: `clear` and
  /// `without` truncate the list to length 0. `map` and `members`: `clear` and `without` call
  /// `Mapping::clear` and `Set::clear`. `option_vec`, `option_map` and `option_members` change no
  /// ordinary family.
  pub const fn changes(self) -> &'static [Family] {
    match self {
      Self::Option => &[Family::Set, Family::With, Family::Clear, Family::Without],
      Self::Vec | Self::Map | Self::Members => &[Family::Clear, Family::Without],
      Self::OptionVec | Self::OptionMap | Self::OptionMembers => &[],
    }
  }

  /// Returns the families that the word switches on, each of which can be switched off.
  ///
  /// `option`: the const storage roles `x_ref()` and `x_ref_mut()`, through `Option::as_ref`
  /// and `Option::as_mut`, and nothing else. `vec`, `map` and `members`: the rows of the word's
  /// table that are on by default (the append builder only with a singular) and `take`.
  /// `option_vec`, `option_map` and `option_members`: the read rows of the word's table.
  pub const fn switches_on(self) -> &'static [Family] {
    match self {
      Self::Option => &[Family::Ref, Family::RefMut],
      Self::Vec => &[
        Family::Vec(VecKey::Push),
        Family::Vec(VecKey::With),
        Family::Vec(VecKey::Extend),
        Family::Vec(VecKey::Insert),
        Family::Vec(VecKey::Remove),
        Family::Vec(VecKey::Pop),
        Family::Vec(VecKey::Retain),
        Family::Vec(VecKey::Truncate),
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
      Self::Members => &[
        Family::Members(SetRow::Insert),
        Family::Members(SetRow::With),
        Family::Members(SetRow::Extend),
        Family::Members(SetRow::Remove),
        Family::Members(SetRow::Retain),
        Family::Take,
      ],
      Self::OptionVec => &[
        Family::OptionVec(OptionVecRow::Map),
        Family::OptionVec(OptionVecRow::MapOr),
        Family::OptionVec(OptionVecRow::MapOrElse),
        Family::OptionVec(OptionVecRow::IsSomeAnd),
        Family::OptionVec(OptionVecRow::IsNoneOr),
        Family::OptionVec(OptionVecRow::MapInto),
        Family::OptionVec(OptionVecRow::OrEmpty),
        Family::OptionVec(OptionVecRow::AsDeref),
        Family::OptionVec(OptionVecRow::IsNoneOrEmpty),
      ],
      Self::OptionMap => &[
        Family::OptionMap(OptionMapRow::Map),
        Family::OptionMap(OptionMapRow::MapOr),
        Family::OptionMap(OptionMapRow::MapOrElse),
        Family::OptionMap(OptionMapRow::IsSomeAnd),
        Family::OptionMap(OptionMapRow::IsNoneOr),
        Family::OptionMap(OptionMapRow::MapInto),
        Family::OptionMap(OptionMapRow::AsDeref),
        Family::OptionMap(OptionMapRow::IsNoneOrEmpty),
      ],
      Self::OptionMembers => &[
        Family::OptionMembers(OptionSetRow::Map),
        Family::OptionMembers(OptionSetRow::MapOr),
        Family::OptionMembers(OptionSetRow::MapOrElse),
        Family::OptionMembers(OptionSetRow::IsSomeAnd),
        Family::OptionMembers(OptionSetRow::IsNoneOr),
        Family::OptionMembers(OptionSetRow::MapInto),
        Family::OptionMembers(OptionSetRow::AsDeref),
        Family::OptionMembers(OptionSetRow::IsNoneOrEmpty),
      ],
    }
  }
}
