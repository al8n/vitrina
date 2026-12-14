//! The method families, the rows of the `vec` table and the shape words, with what each word does
//! as data.

/// A method family of a field: a word of the attribute, such as `set`, or a row of the `vec`
/// table.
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
}

impl Family {
  /// The families that are not rows of the `vec` table, in the order of the attribute's words.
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

  /// Returns the word of the family, as the attribute spells it; a row of the `vec` table is
  /// spelled by its key.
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
    }
  }

  /// Returns the shape word that the family needs, or `None` if it applies to every field.
  pub const fn needs(self) -> Option<ShapeWord> {
    match self {
      Self::MaybeSet | Self::MaybeWith => Some(ShapeWord::Option),
      Self::Vec(_) => Some(ShapeWord::Vec),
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

/// A shape word: what a field states about its type, since nothing is read from its spelling.
///
/// The three columns of what a word does are [`needed_by`](ShapeWord::needed_by),
/// [`changes`](ShapeWord::changes) and [`switches_on`](ShapeWord::switches_on). A family that a
/// word switches on merges like any other, so a type-level `skip(...)` reaches it. The two words
/// are refused together on one field: a nullable list is `option`-shaped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShapeWord {
  /// `option`: the field is an `Option`, whose inner type comes from `vitrina::Optional`.
  Option,
  /// `vec`: the field is a `vitrina::Sequence`, whose element type comes from that trait.
  Vec,
}

impl ShapeWord {
  /// Both shape words.
  pub const ALL: [Self; 2] = [Self::Option, Self::Vec];

  /// Returns the word, as the attribute spells it.
  pub const fn word(self) -> &'static str {
    match self {
      Self::Option => "option",
      Self::Vec => "vec",
    }
  }

  /// Returns the families that need the word: on a field without it, an entry of one of them is
  /// refused.
  ///
  /// `option`: `maybe_set` and `maybe_with`. `vec`: the fifteen rows of the `vec` table; `take`,
  /// its sixteenth key, is type-blind and needs no word.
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
    }
  }

  /// Returns the families whose method changes under the word.
  ///
  /// `option`: `set` and `with` take the inner type and wrap it in `Some`, and `clear` and
  /// `without` assign `None`, const where the old value has no drop glue. `vec`: `clear` and
  /// `without` truncate the list to length 0.
  pub const fn changes(self) -> &'static [Family] {
    match self {
      Self::Option => &[Family::Set, Family::With, Family::Clear, Family::Without],
      Self::Vec => &[Family::Clear, Family::Without],
    }
  }

  /// Returns the families that the word switches on, each of which can be switched off.
  ///
  /// `option`: the const storage roles `x_ref()` and `x_ref_mut()`, through `Option::as_ref`
  /// and `Option::as_mut`, and nothing else. `vec`: the rows of the table that are on by default
  /// (the append builder only with a singular) and `take`.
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
    }
  }
}
