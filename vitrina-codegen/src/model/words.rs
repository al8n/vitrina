//! The method families, the rows of the `vec`, `map` and `members` tables and the shape words,
//! with what each word does as data.

/// A method family of a field: a word of the attribute, such as `set`, or a row of a table: the
/// `vec`, `map` or `members` table.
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
  /// `take`: `take_x(&mut self)`, through `core::mem::take`.
  Take,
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
}

impl Family {
  /// The families that are not rows of a table, in the order of the attribute's words.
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
      Self::Toggle => "toggle",
      Self::SetIf => "set_if",
      Self::WithIf => "with_if",
      Self::Vec(key) => key.key(),
      Self::Map(row) => row.key(),
      Self::Members(row) => row.key(),
    }
  }

  /// Returns the shape word that the family needs, or `None` if it applies to every field.
  pub const fn needs(self) -> Option<ShapeWord> {
    match self {
      Self::MaybeSet | Self::MaybeWith => Some(ShapeWord::Option),
      Self::Vec(_) => Some(ShapeWord::Vec),
      Self::Map(_) => Some(ShapeWord::Map),
      Self::Members(_) => Some(ShapeWord::Members),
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
/// The table has sixteen keys. Fifteen are here; the sixteenth, `take`, is the type-blind `take`
/// family ([`Family::Take`]), which the `vec` word switches on. On a field `vec(take = false)` is
/// `skip(take)`; at type level it switches that default off for the `vec` fields
/// ([`VecTable::take`](crate::VecTable::take)).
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
/// The table has eleven keys. Ten are here; the eleventh, `take`, is the type-blind `take` family
/// ([`Family::Take`]), which the `map` word switches on. On a field `map(take = false)` is
/// `skip(take)`; at type level it switches that default off for the `map` fields
/// ([`MapTable::take`](crate::MapTable::take)).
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
/// The table has nine keys. Eight are here; the ninth, `take`, is the type-blind `take` family
/// ([`Family::Take`]), which the `members` word switches on. On a field `members(take = false)`
/// is `skip(take)`; at type level it switches that default off for the `members` fields
/// ([`SetTable::take`](crate::SetTable::take)).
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

/// A shape word: what a field states about its type, since nothing is read from its spelling.
///
/// The three columns of what a word does are [`needed_by`](ShapeWord::needed_by),
/// [`changes`](ShapeWord::changes) and [`switches_on`](ShapeWord::switches_on). A family that a
/// word switches on merges like any other, so a type-level `skip(...)` reaches it. A field has one
/// shape, so two words on one field are refused: a nullable list, map or set is `option`-shaped.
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
}

impl ShapeWord {
  /// Every shape word.
  ///
  /// It is a slice, so that a word added later changes no type.
  pub const WORDS: &'static [Self] = &[Self::Option, Self::Vec, Self::Map, Self::Members];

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
    }
  }

  /// Returns the families that need the word: on a field without it, an entry of one of them is
  /// refused.
  ///
  /// `option`: `maybe_set` and `maybe_with`. `vec`: the fifteen rows of the `vec` table; `take`,
  /// its sixteenth key, is type-blind and needs no word. `map` and `members`: the rows of their
  /// tables, and not `take`, likewise.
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
    }
  }

  /// Returns the families whose method changes under the word.
  ///
  /// `option`: `set` and `with` take the inner type and wrap it in `Some`, and `clear` and
  /// `without` assign `None`, const where the old value has no drop glue. `vec`: `clear` and
  /// `without` truncate the list to length 0. `map` and `members`: `clear` and `without` call
  /// `Mapping::clear` and `Set::clear`.
  pub const fn changes(self) -> &'static [Family] {
    match self {
      Self::Option => &[Family::Set, Family::With, Family::Clear, Family::Without],
      Self::Vec | Self::Map | Self::Members => &[Family::Clear, Family::Without],
    }
  }

  /// Returns the families that the word switches on, each of which can be switched off.
  ///
  /// `option`: the const storage roles `x_ref()` and `x_ref_mut()`, through `Option::as_ref`
  /// and `Option::as_mut`, and nothing else. `vec`, `map` and `members`: the rows of the word's
  /// table that are on by default (the append builder only with a singular) and `take`.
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
    }
  }
}
