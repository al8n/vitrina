//! The `map` and `members` tables: each test builds a model, checks its golden, and says what the
//! text must show. `tests/compiled.rs` compiles the same files and calls every method they define.

use syn::{Generics, WherePredicate, parse_quote};
use vitrina_codegen::{
  ClearSpec, Families, Family, FieldModel, FieldShape, MapRow, MapShape, Rule, SetRow, SetShape,
  ShapeWord, StructModel, WithoutSpec,
};

use super::common::{golden, ident, model, named, ty, with_families};

/// A field of the `map` table with the given rows switched on, its getter off, and `clear` and
/// `without` when `clears` is set.
fn map_field(field: FieldModel, shape: MapShape, rows: &[MapRow], clears: bool) -> FieldModel {
  with_families(field.with_shape(FieldShape::Map(shape)), |f| {
    let mut f = with_clears(f.with_skips(vec![Family::Get]), clears);
    for &row in rows {
      f.map_mut().row_mut(row).set_enabled(true);
    }
    f
  })
}

/// A field of the `members` table, as [`map_field`] is of the `map` table.
fn members_field(field: FieldModel, shape: SetShape, rows: &[SetRow], clears: bool) -> FieldModel {
  with_families(field.with_shape(FieldShape::Members(shape)), |f| {
    let mut f = with_clears(f.with_skips(vec![Family::Get]), clears);
    for &row in rows {
      f.members_mut().row_mut(row).set_enabled(true);
    }
    f
  })
}

fn with_clears(families: Families, clears: bool) -> Families {
  if clears {
    families
      .with_clears(vec![ClearSpec::new()])
      .with_withouts(vec![WithoutSpec::new()])
  } else {
    families
  }
}

fn map_rows_but_with() -> Vec<MapRow> {
  MapRow::ALL
    .iter()
    .copied()
    .filter(|&row| row != MapRow::With)
    .collect()
}

fn set_rows_but_with() -> Vec<SetRow> {
  SetRow::ALL
    .iter()
    .copied()
    .filter(|&row| row != SetRow::With)
    .collect()
}

#[test]
fn map_and_members_tables_with_stated_types() {
  // Every row of both tables on concrete fields, with the key, value and member stated, and
  // `clear`, `without` and `take` under each word. A row that names a stated type binds it, so the
  // two agree exactly: a by-value argument cannot coerce to the storage's type instead. A row that
  // names none carries no clause but a lookup's.
  let scores = map_field(
    named("scores", "F"),
    MapShape::new()
      .with_singular(ident("score"))
      .with_key(ty("String"))
      .with_value(ty("u32")),
    MapRow::ALL,
    true,
  );
  let tags = members_field(
    named("tags", "G"),
    SetShape::new()
      .with_singular(ident("tag"))
      .with_member(ty("String")),
    SetRow::ALL,
    true,
  );
  let text = golden(
    "map_and_members_tables_with_stated_types",
    &model(vec![scores, tags]),
  );
  for part in [
    "pub fn clear_scores(&mut self) -> &mut Self {\n        <F as ::vitrina::Mapping>::clear(&mut self.scores);",
    "#[must_use]\n    pub fn without_tags(mut self) -> Self {\n        <G as ::vitrina::Set>::clear(&mut self.tags);",
    "pub fn take_scores(&mut self) -> F {",
    "pub fn get_score<__VitrinaI: ?::core::marker::Sized>(",
    ") -> ::core::option::Option<&u32>\n    where\n        F: ::vitrina::MapLookup<__VitrinaI, Value = u32>,\n    {",
    "pub fn get_score_mut<__VitrinaI: ?::core::marker::Sized>(",
    "pub fn contains_score<__VitrinaI: ?::core::marker::Sized>(",
    "#[must_use]\n    pub fn with_score(",
    "pub fn scores_extend(",
    "__vitrina_iter: impl ::core::iter::IntoIterator<Item = (String, u32)>,",
    "pub fn remove_score<__VitrinaI: ?::core::marker::Sized>(",
    "pub fn scores_retain(",
    "pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(",
    "G: ::vitrina::SetLookup<__VitrinaI>,",
    "pub fn insert_tag(&mut self, __vitrina_member: String) -> ::core::primitive::bool\n    where\n        G: ::vitrina::Set<Member = String>,\n    {",
    "#[must_use]\n    pub fn with_tag(mut self, __vitrina_member: String) -> Self\n    where\n        G: ::vitrina::Set<Member = String>,\n    {",
    "pub fn tags_len(&self) -> ::core::primitive::usize {",
  ] {
    assert!(text.contains(part), "{part}");
  }
  for (part, count) in [
    ("F: ::vitrina::Mapping<Key = String, Value = u32>,", 4),
    ("F: ::vitrina::MapLookup<__VitrinaI, Value = u32>,", 3),
    ("F: ::vitrina::MapLookup<__VitrinaI>,", 1),
    ("G: ::vitrina::Set<Member = String>,", 4),
    ("G: ::vitrina::SetLookup<__VitrinaI>,", 2),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
  // On a concrete field the impl answers for a row that names no stated type.
  assert!(!text.contains("F: ::vitrina::Mapping,"));
  assert!(!text.contains("G: ::vitrina::Set,"));
  assert!(!text.contains("::core::marker::Sized,"));
}

#[test]
fn map_and_members_tables_without_stated_types() {
  // The same rows with no stated type: the signatures name `Key<F>`, `Value<F>` and `Member<G>`.
  let scores = map_field(
    named("scores", "F"),
    MapShape::new().with_singular(ident("score")),
    MapRow::ALL,
    true,
  );
  let tags = members_field(
    named("tags", "G"),
    SetShape::new().with_singular(ident("tag")),
    SetRow::ALL,
    true,
  );
  let text = golden(
    "map_and_members_tables_without_stated_types",
    &model(vec![scores, tags]),
  );
  for part in [
    "__vitrina_key: ::vitrina::Key<F>,",
    "__vitrina_value: ::vitrina::Value<F>,",
    ") -> ::core::option::Option<::vitrina::Value<F>>",
    "::core::option::Option<&::vitrina::Value<F>>",
    "__vitrina_member: ::vitrina::Member<G>",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn map_and_members_tables_without_item() {
  // Without `item` every row is `<field>_<key>`, and the append builder does not exist.
  let scores = map_field(
    named("scores", "F"),
    MapShape::new(),
    &map_rows_but_with(),
    false,
  );
  let tags = members_field(
    named("tags", "G"),
    SetShape::new(),
    &set_rows_but_with(),
    false,
  );
  let text = golden(
    "map_and_members_tables_without_item",
    &model(vec![scores, tags]),
  );
  for part in [
    "pub fn scores_get<",
    "pub fn scores_get_mut<",
    "pub fn scores_contains_key<",
    "pub fn scores_insert(",
    "pub fn scores_remove<",
    "pub fn tags_contains<",
    "pub fn tags_insert(",
    "pub fn tags_remove<",
  ] {
    assert!(text.contains(part), "{part}");
  }
  assert!(!text.contains("pub fn with_"));
}

#[test]
fn map_and_members_rows_bind_their_stated_types() {
  // Fields that name the item's parameters: every row carries a clause on the field type, and the
  // clause binds each type the row states. `HashMap<K, V>: Mapping` alone would leave `K` to meet
  // `<HashMap<K, V> as Mapping>::Key`, which is E0308.
  let m = map_field(
    named("m", "HashMap<K, V>"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_key(ty("K"))
      .with_value(ty("V")),
    MapRow::ALL,
    true,
  );
  let s = members_field(
    named("s", "BTreeSet<K>"),
    SetShape::new()
      .with_singular(ident("member"))
      .with_member(ty("K")),
    SetRow::ALL,
    true,
  );
  let generics: Generics = parse_quote!(<K, V>);
  let text = golden(
    "map_and_members_rows_bind_their_stated_types",
    &model(vec![m, s]).with_generics(generics),
  );
  for part in [
    "HashMap<K, V>: ::vitrina::Mapping<Key = K, Value = V>,",
    "HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI, Value = V>,",
    "HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI>,",
    "BTreeSet<K>: ::vitrina::Set<Member = K>,",
    "BTreeSet<K>: ::vitrina::SetLookup<__VitrinaI>,",
    "pub fn m_len(&self) -> ::core::primitive::usize\n    where\n        HashMap<K, V>: ::vitrina::Mapping,\n    {",
    "pub fn clear_s(&mut self) -> &mut Self\n    where\n        BTreeSet<K>: ::vitrina::Set,\n    {",
    "HashMap<K, V>: ::core::default::Default,",
    "HashMap<K, V>: ::vitrina::Mapping<Key = K, Value = V>,\n        K: ::core::marker::Sized,\n        V: ::core::marker::Sized,\n        Self: ::core::marker::Sized,",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn map_and_members_rows_on_a_non_null_key() {
  // A generated tree's key: the non-null form of a bounded parameter, `K::NonNull`, bound by name.
  let m = map_field(
    named("m", "HashMap<K::NonNull, V>"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_key(ty("K::NonNull"))
      .with_value(ty("V")),
    MapRow::ALL,
    false,
  );
  let s = members_field(
    named("s", "BTreeSet<K::NonNull>"),
    SetShape::new()
      .with_singular(ident("member"))
      .with_member(ty("K::NonNull")),
    SetRow::ALL,
    false,
  );
  let phantom = with_families(
    named(
      "__phantom",
      "::core::marker::PhantomData<fn() -> (K, V, K::NonNull)>",
    ),
    |f| f.with_skip_all(true),
  );
  let generics: Generics = parse_quote!(<K: ::vitrina::Nullness<Scope>, V>);
  let text = golden(
    "map_and_members_rows_on_a_non_null_key",
    &model(vec![m, s, phantom]).with_generics(generics),
  );
  for part in [
    "impl<K: ::vitrina::Nullness<Scope>, V> S<K, V> {",
    "HashMap<K::NonNull, V>: ::vitrina::Mapping<Key = K::NonNull, Value = V>,",
    "HashMap<K::NonNull, V>: ::vitrina::MapLookup<__VitrinaI, Value = V>,",
    "BTreeSet<K::NonNull>: ::vitrina::Set<Member = K::NonNull>,",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn a_map_on_a_field_that_names_only_a_lifetime() {
  // A lifetime is a parameter of the item as a type is: the rows carry the clause, bound.
  let words = map_field(
    named("words", "HashMap<&'a str, u32>"),
    MapShape::new()
      .with_singular(ident("word"))
      .with_key(ty("&'a str"))
      .with_value(ty("u32")),
    MapRow::ALL,
    false,
  );
  let generics: Generics = parse_quote!(<'a>);
  let text = golden(
    "a_map_on_a_field_that_names_only_a_lifetime",
    &model(vec![words]).with_generics(generics),
  );
  for part in [
    "HashMap<&'a str, u32>: ::vitrina::Mapping<Key = &'a str, Value = u32>,",
    "HashMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI, Value = u32>,",
    "HashMap<&'a str, u32>: ::vitrina::Mapping,",
  ] {
    assert!(text.contains(part), "{part}");
  }
  // The key names `'a`, and the rows that name it bound it; `u32` names no parameter.
  assert_eq!(
    text
      .matches("        &'a str: ::core::marker::Sized,")
      .count(),
    4
  );
  assert!(!text.contains("u32: ::core::marker::Sized"));
}

#[test]
fn map_and_members_rows_bound_sized_every_type_they_name() {
  // `B: Set<Member = T>` with `T: ?Sized`: `Member<B>` is `T`. Each row that names a key, value or
  // member bounds it `Sized`, whether it moves, borrows or iterates it, so the struct is a type
  // for an unsized `T`, and each row exists for a sized one.
  let tags = members_field(
    named("tags", "B"),
    SetShape::new().with_singular(ident("tag")),
    SetRow::ALL,
    true,
  );
  let index = map_field(
    named("index", "M"),
    MapShape::new().with_singular(ident("entry")),
    MapRow::ALL,
    true,
  );
  let phantom = with_families(
    named(
      "__phantom",
      "::core::marker::PhantomData<(Box<T>, Box<K>, Box<V>)>",
    ),
    |f| f.with_skip_all(true),
  );
  let generics: Generics = parse_quote!(
    <
      T: ?Sized,
      K: ?Sized,
      V: ?Sized,
      B: ::vitrina::Set<Member = T>,
      M: ::vitrina::Mapping<Key = K, Value = V>,
    >
  );
  let text = golden(
    "map_and_members_rows_bound_sized_every_type_they_name",
    &model(vec![tags, index, phantom]).with_generics(generics),
  );
  // The member: `insert`, `with`, `extend` and `retain`. The key: the same four of the map. The
  // value: those, `get`, `get_mut` and `remove`.
  for (part, count) in [
    ("::vitrina::Member<B>: ::core::marker::Sized,", 4),
    ("::vitrina::Key<M>: ::core::marker::Sized,", 4),
    ("::vitrina::Value<M>: ::core::marker::Sized,", 7),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
  for part in [
    "    ) -> ::core::option::Option<&::vitrina::Value<M>>\n    where\n        M: ::vitrina::MapLookup<__VitrinaI>,\n        ::vitrina::Value<M>: ::core::marker::Sized,\n    {",
    "B: ::vitrina::Set,\n        ::vitrina::Member<B>: ::core::marker::Sized,\n        Self: ::core::marker::Sized,",
    // A row that names no type takes no bound.
    "pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(\n        &self,\n        __vitrina_member: &__VitrinaI,\n    ) -> ::core::primitive::bool\n    where\n        B: ::vitrina::SetLookup<__VitrinaI>,\n    {",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn map_and_members_rows_bound_sized_a_stated_unsized_parameter() {
  // The same item with its parameters stated as the key, value and member: each row binds them,
  // and bounds `Sized` those it names.
  let tags = members_field(
    named("tags", "B"),
    SetShape::new()
      .with_singular(ident("tag"))
      .with_member(ty("T")),
    SetRow::ALL,
    false,
  );
  let index = map_field(
    named("index", "M"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_key(ty("K"))
      .with_value(ty("V")),
    MapRow::ALL,
    false,
  );
  let phantom = with_families(
    named(
      "__phantom",
      "::core::marker::PhantomData<(Box<T>, Box<K>, Box<V>)>",
    ),
    |f| f.with_skip_all(true),
  );
  let generics: Generics = parse_quote!(
    <
      T: ?Sized,
      K: ?Sized,
      V: ?Sized,
      B: ::vitrina::Set<Member = T>,
      M: ::vitrina::Mapping<Key = K, Value = V>,
    >
  );
  let text = golden(
    "map_and_members_rows_bound_sized_a_stated_unsized_parameter",
    &model(vec![tags, index, phantom]).with_generics(generics),
  );
  for (part, count) in [
    ("        T: ::core::marker::Sized,", 4),
    ("        K: ::core::marker::Sized,", 4),
    ("        V: ::core::marker::Sized,", 7),
    ("        M: ::vitrina::MapLookup<__VitrinaI, Value = V>,", 3),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
  assert!(text.contains(
    "pub fn insert_tag(&mut self, __vitrina_member: T) -> ::core::primitive::bool\n    where\n        B: ::vitrina::Set<Member = T>,\n        T: ::core::marker::Sized,\n    {"
  ));
}

#[test]
fn a_stated_own_projection_is_left_out_of_the_clause() {
  // Each stated type but `n`'s key and `d`'s key is the field's own projection, written exactly
  // through the runtime's path: a qualified path, `<M as ::vitrina::Mapping>::Key`, or the
  // runtime's alias, `::vitrina::Value<M>`, on a field written `N<>` or `HashMap<String, u32,>`
  // too. An equality of a projection with itself overflows (E0275): the clause keeps the trait and
  // leaves the type out.
  let m = map_field(
    named("m", "M"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_key(ty("<M as ::vitrina::Mapping>::Key"))
      .with_value(ty("::vitrina::Value<M>")),
    MapRow::ALL,
    false,
  );
  let n = map_field(
    named("n", "N<>"),
    MapShape::new()
      .with_singular(ident("pair"))
      .with_key(ty("u32"))
      .with_value(ty("<N as ::vitrina::Mapping>::Value")),
    MapRow::ALL,
    false,
  );
  let b = members_field(
    named("b", "B"),
    SetShape::new()
      .with_singular(ident("tag"))
      .with_member(ty("<B as ::vitrina::Set>::Member")),
    SetRow::ALL,
    false,
  );
  let c = members_field(
    named("c", "C"),
    SetShape::new()
      .with_singular(ident("label"))
      .with_member(ty("::vitrina::Member<C>")),
    SetRow::ALL,
    false,
  );
  let d = map_field(
    named("d", "HashMap<String, u32,>"),
    MapShape::new()
      .with_singular(ident("score"))
      .with_key(ty("String"))
      .with_value(ty("::vitrina::Value<HashMap<String, u32>>")),
    MapRow::ALL,
    false,
  );
  let generics: Generics = parse_quote!(<M, N, B, C>);
  let text = golden(
    "a_stated_own_projection_is_left_out_of_the_clause",
    &model(vec![m, n, b, c, d]).with_generics(generics),
  );
  for part in [
    "Key = <M as",
    "Value = ::vitrina::Value<M>",
    "Value = <N as",
    "Member = <B as",
    "Member = ::vitrina::Member<C>",
    "Value = ::vitrina::Value<HashMap",
  ] {
    assert!(!text.contains(part), "{part}");
  }
  for (part, count) in [
    ("        M: ::vitrina::Mapping,", 6),
    ("        N: ::vitrina::Mapping<Key = u32>,", 4),
    ("        B: ::vitrina::Set,", 6),
    ("        C: ::vitrina::Set,", 6),
    (
      "        HashMap<String, u32>: ::vitrina::Mapping<Key = String>,",
      4,
    ),
    (
      "        <M as ::vitrina::Mapping>::Key: ::core::marker::Sized,",
      4,
    ),
    ("        ::vitrina::Value<M>: ::core::marker::Sized,", 7),
    (
      "        <N as ::vitrina::Mapping>::Value: ::core::marker::Sized,",
      7,
    ),
    (
      "        <B as ::vitrina::Set>::Member: ::core::marker::Sized,",
      4,
    ),
    ("        ::vitrina::Member<C>: ::core::marker::Sized,", 4),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
  // `d`'s storage names no parameter: its projection takes no bound, which rustc would check
  // where it is written.
  assert!(!text.contains("::vitrina::Value<HashMap<String, u32>>: ::core::marker::Sized"));
}

#[test]
fn concrete_storage_binds_a_stated_type_that_names_a_parameter() {
  // The storage names no parameter, and the stated value and member do: the rows bind them, so
  // each exists where `T` is the storage's type, and the struct is a type for any `T`. Without the
  // binding, `HashMap<String, usize>`'s impl answers, and a `T` never meets its `usize` (E0308).
  let data = map_field(
    named("data", "HashMap<String, usize>"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_key(ty("String"))
      .with_value(ty("T")),
    MapRow::ALL,
    false,
  );
  let tags = members_field(
    named("tags", "BTreeSet<usize>"),
    SetShape::new()
      .with_singular(ident("tag"))
      .with_member(ty("T")),
    SetRow::ALL,
    false,
  );
  let other = with_families(named("other", "T"), |f| f.with_skip_all(true));
  let generics: Generics = parse_quote!(<T>);
  let text = golden(
    "concrete_storage_binds_a_stated_type_that_names_a_parameter",
    &model(vec![data, tags, other]).with_generics(generics),
  );
  for (part, count) in [
    (
      "        HashMap<String, usize>: ::vitrina::Mapping<Key = String, Value = T>,",
      4,
    ),
    (
      "        HashMap<String, usize>: ::vitrina::MapLookup<__VitrinaI, Value = T>,",
      3,
    ),
    (
      "        HashMap<String, usize>: ::vitrina::MapLookup<__VitrinaI>,",
      1,
    ),
    ("        BTreeSet<usize>: ::vitrina::Set<Member = T>,", 4),
    ("        T: ::core::marker::Sized,", 11),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
  // `len` and `is_empty` name no stated type: the impl answers.
  assert!(!text.contains("HashMap<String, usize>: ::vitrina::Mapping,"));
  assert!(!text.contains("BTreeSet<usize>: ::vitrina::Set,"));
}

#[test]
fn an_ordinary_spelling_of_a_projection_is_bound() {
  // `<M as other::Mapping>::Value` names a trait of the user's that shares `Mapping`'s name: the
  // emitter reads a projection only through the runtime's path, so this is a type like any other,
  // and each row binds it.
  let m = map_field(
    named("m", "M"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_value(ty("<M as other::Mapping>::Value")),
    MapRow::ALL,
    false,
  );
  let mut generics: Generics = parse_quote!(<M>);
  generics
    .make_where_clause()
    .predicates
    .push(parse_quote!(M: other::Mapping));
  let text = golden(
    "an_ordinary_spelling_of_a_projection_is_bound",
    &model(vec![m]).with_generics(generics),
  );
  for (part, count) in [
    (
      "        M: ::vitrina::Mapping<Value = <M as other::Mapping>::Value>,",
      4,
    ),
    (
      "        M: ::vitrina::MapLookup<__VitrinaI, Value = <M as other::Mapping>::Value>,",
      3,
    ),
    (
      "        <M as other::Mapping>::Value: ::core::marker::Sized,",
      7,
    ),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
}

#[test]
fn an_array_stated_type_bounds_its_element() {
  // `[T; 2]` with `T: ?Sized` needs `T: Sized` wherever it is written, a borrowed `get` included,
  // and `[T; 2]: Sized` alone does not bound `T` (E0277): each row that names it bounds both.
  let m = map_field(
    named("m", "M"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_value(ty("[T; 2]")),
    MapRow::ALL,
    false,
  );
  let s = members_field(
    named("s", "B"),
    SetShape::new()
      .with_singular(ident("tag"))
      .with_member(ty("[T; 2]")),
    SetRow::ALL,
    false,
  );
  let phantom = with_families(
    named("__phantom", "::core::marker::PhantomData<Box<T>>"),
    |f| f.with_skip_all(true),
  );
  let generics: Generics = parse_quote!(<T: ?Sized, M, B>);
  let text = golden(
    "an_array_stated_type_bounds_its_element",
    &model(vec![m, s, phantom]).with_generics(generics),
  );
  for (part, count) in [
    ("        [T; 2]: ::core::marker::Sized,", 11),
    ("        T: ::core::marker::Sized,", 11),
    ("        M: ::vitrina::Mapping<Value = [T; 2]>,", 4),
    ("        B: ::vitrina::Set<Member = [T; 2]>,", 4),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
}

#[test]
fn concrete_storage_bounds_the_type_its_equality_gives() {
  // The storage names no parameter of the item, and the where-clause equates its value and member
  // with `?Sized` parameters. A bound on the projection would name no parameter, and rustc checks
  // such a bound where it is written, through that equality, refusing it for every `T`: the rows
  // bound the parameters the equalities give instead.
  let m = map_field(
    named("m", "BTreeMap<u8, u8>"),
    MapShape::new().with_singular(ident("entry")),
    MapRow::ALL,
    false,
  );
  let s = members_field(
    named("s", "BTreeSet<u8>"),
    SetShape::new().with_singular(ident("tag")),
    SetRow::ALL,
    false,
  );
  let phantom = with_families(
    named("__phantom", "::core::marker::PhantomData<(Box<T>, Box<V>)>"),
    |f| f.with_skip_all(true),
  );
  let mut generics: Generics = parse_quote!(<T: ?Sized, V: ?Sized>);
  let predicates = &mut generics.make_where_clause().predicates;
  predicates.push(parse_quote!(BTreeMap<u8, u8>: ::vitrina::Mapping<Value = V>));
  predicates.push(parse_quote!(BTreeSet<u8>: ::vitrina::Set<Member = T>));
  let text = golden(
    "concrete_storage_bounds_the_type_its_equality_gives",
    &model(vec![m, s, phantom]).with_generics(generics),
  );
  for (part, count) in [
    ("        T: ::core::marker::Sized,", 4),
    ("        V: ::core::marker::Sized,", 7),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
  assert!(!text.contains("<u8, u8>>: ::core::marker::Sized"));
  assert!(!text.contains("u8>>: ::core::marker::Sized"));
}

#[test]
fn lifetime_only_storage_bounds_its_projection_sized() {
  // The storage names only `'a`, so a bound on its projection names a parameter of the item, and
  // normalises through the where-clause's equalities to the `?Sized` parameters they give.
  let m = map_field(
    named("m", "BTreeMap<&'a str, u32>"),
    MapShape::new().with_singular(ident("entry")),
    MapRow::ALL,
    false,
  );
  let s = members_field(
    named("s", "BTreeSet<&'a str>"),
    SetShape::new().with_singular(ident("tag")),
    SetRow::ALL,
    false,
  );
  let phantom = with_families(
    named("__phantom", "::core::marker::PhantomData<(Box<T>, Box<V>)>"),
    |f| f.with_skip_all(true),
  );
  let mut generics: Generics = parse_quote!(<'a, T: ?Sized, V: ?Sized>);
  let predicates = &mut generics.make_where_clause().predicates;
  predicates.push(parse_quote!(BTreeMap<&'a str, u32>: ::vitrina::Mapping<Value = V>));
  predicates.push(parse_quote!(BTreeSet<&'a str>: ::vitrina::Set<Member = T>));
  let text = golden(
    "lifetime_only_storage_bounds_its_projection_sized",
    &model(vec![m, s, phantom]).with_generics(generics),
  );
  for (part, count) in [
    (
      "        ::vitrina::Key<BTreeMap<&'a str, u32>>: ::core::marker::Sized,",
      4,
    ),
    (
      "        ::vitrina::Value<BTreeMap<&'a str, u32>>: ::core::marker::Sized,",
      7,
    ),
    (
      "        ::vitrina::Member<BTreeSet<&'a str>>: ::core::marker::Sized,",
      4,
    ),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
}

#[test]
fn a_nested_element_is_bound_sized() {
  // An element nested in a stated type needs `Sized` as much as one at the top: `Box<[T]>` and
  // `fn([T; 2]) -> u8` each need `T: Sized`, which a bound on the whole type does not give
  // (E0277). An element that names a lifetime its signature elides is not checked by rustc, and
  // a bound on it would name the lifetime outside the signature: it is left alone.
  let m = map_field(
    named("m", "M"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_value(ty("Box<[T]>")),
    MapRow::ALL,
    false,
  );
  let s = members_field(
    named("s", "B"),
    SetShape::new()
      .with_singular(ident("tag"))
      .with_member(ty("fn([T; 2]) -> u8")),
    SetRow::ALL,
    false,
  );
  let n = map_field(
    named("n", "N"),
    MapShape::new()
      .with_singular(ident("pair"))
      .with_value(ty("fn([W<'_, T>; 2])")),
    MapRow::ALL,
    false,
  );
  let phantom = with_families(
    named("__phantom", "::core::marker::PhantomData<Box<T>>"),
    |f| f.with_skip_all(true),
  );
  let generics: Generics = parse_quote!(<T: ?Sized, M, B, N>);
  let text = golden(
    "a_nested_element_is_bound_sized",
    &model(vec![m, s, n, phantom]).with_generics(generics),
  );
  for (part, count) in [
    ("        Box<[T]>: ::core::marker::Sized,", 7),
    ("        fn([T; 2]) -> u8: ::core::marker::Sized,", 4),
    ("        fn([W<'_, T>; 2]): ::core::marker::Sized,", 7),
    ("        T: ::core::marker::Sized,", 11),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
  assert!(!text.contains("W<'_, T>: ::core::marker::Sized"));
}

#[test]
fn a_bound_of_the_field_or_the_row_equates_concrete_storage() {
  // The field's own bounds and a row's are in the clause as much as the item's where-clause, and
  // an equality there gives a projection of concrete storage a `?Sized` parameter as well. A
  // field's bound is in every row of the field, and a row's in that row alone: `insert` bounds
  // `T`, and the other rows that name the member, with no such equality, do not.
  let m = map_field(
    named("m", "BTreeMap<String, u8>").with_bounds(vec![
      parse_quote!(BTreeMap<String, u8>: ::vitrina::Mapping<Value = V>),
    ]),
    MapShape::new().with_singular(ident("entry")),
    MapRow::ALL,
    false,
  );
  let mut s = members_field(
    named("s", "BTreeSet<u8>"),
    SetShape::new().with_singular(ident("tag")),
    SetRow::ALL,
    false,
  );
  s.families_mut()
    .members_mut()
    .row_mut(SetRow::Insert)
    .common_mut()
    .set_bounds(vec![parse_quote!(BTreeSet<u8>: ::vitrina::Set<Member = T>)]);
  let phantom = with_families(
    named("__phantom", "::core::marker::PhantomData<(Box<T>, Box<V>)>"),
    |f| f.with_skip_all(true),
  );
  let generics: Generics = parse_quote!(<T: ?Sized, V: ?Sized>);
  let text = golden(
    "a_bound_of_the_field_or_the_row_equates_concrete_storage",
    &model(vec![m, s, phantom]).with_generics(generics),
  );
  for (part, count) in [
    ("        V: ::core::marker::Sized,", 7),
    ("        T: ::core::marker::Sized,", 1),
  ] {
    assert_eq!(text.matches(part).count(), count, "{part}");
  }
  assert!(!text.contains("u8>>: ::core::marker::Sized"));
}

#[test]
fn an_equivalent_spelling_of_an_own_projection_is_left_out() {
  // `fn(T,)` is `fn(T)`, `BTreeMap::<u32, T>` is `BTreeMap<u32, T>`, `Mapping<>` is `Mapping`:
  // the field's own projection in any spelling of the field's type is left out of the clause, as
  // an equality of the projection with itself overflows rustc (E0275).
  let s = members_field(
    named("s", "BTreeSet<fn(T,)>"),
    SetShape::new()
      .with_singular(ident("tag"))
      .with_member(ty("::vitrina::Member<BTreeSet<fn(T)>>")),
    SetRow::ALL,
    false,
  );
  let m = map_field(
    named("m", "BTreeMap::<u32, T>"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_value(ty("<BTreeMap<u32, T> as ::vitrina::Mapping<>>::Value")),
    MapRow::ALL,
    false,
  );
  let generics: Generics = parse_quote!(<T>);
  let text = golden(
    "an_equivalent_spelling_of_an_own_projection_is_left_out",
    &model(vec![s, m]).with_generics(generics),
  );
  assert!(!text.contains("Member ="));
  assert!(!text.contains("Value ="));
  assert_eq!(
    text
      .matches("        ::vitrina::Member<BTreeSet<fn(T)>>: ::core::marker::Sized,")
      .count(),
    4
  );
}

#[test]
fn raw_const_array_length_matches_the_own_projection() {
  let field = members_field(
    named("s", "BTreeSet<[T; r#N]>"),
    SetShape::new().with_member(ty("::vitrina::Member<BTreeSet<[T; N]>>")),
    &[SetRow::Insert],
    false,
  );
  let item = model(vec![field])
    .with_generics(parse_quote!(<T, const N: usize>))
    .emit_item()
    .unwrap();
  let text = super::common::pretty(item);
  assert!(!text.contains("Member ="), "{text}");
}

#[test]
fn grouped_const_generic_crossed_projection_is_refused() {
  let field = map_field(
    named("m", "BTreeMap<u8, Tag<{(2)}>>"),
    MapShape::new().with_key(ty("::vitrina::Value<BTreeMap<u8, Tag<{2}>>>")),
    &[MapRow::Insert],
    false,
  );
  let err = model(vec![field]).emit_item().unwrap_err();
  assert_eq!(err.rule(), &Rule::CrossedProjection("key"));

  let field = map_field(
    named("m", "BTreeMap<u8, Tag<{(2)}>>"),
    MapShape::new().with_value(ty("::vitrina::Key<BTreeMap<u8, Tag<2>>>")),
    &[MapRow::Insert],
    false,
  );
  let err = model(vec![field]).emit_item().unwrap_err();
  assert_eq!(err.rule(), &Rule::CrossedProjection("value"));
}

/// Concrete subjects with an equivalent, differently spelled equality in the selected scope.
fn const_equality_model(kind: &str, scope: &str, binder: bool) -> vitrina_codegen::StructModel {
  let mut field = if kind == "map" {
    let mut field = map_field(
      named("m", "BTreeMap<u8, Tag<{(2)}>>"),
      MapShape::new(),
      &[],
      false,
    );
    for &row in MapRow::ALL {
      field
        .families_mut()
        .map_mut()
        .row_mut(row)
        .set_enabled(row == MapRow::Insert);
    }
    field
  } else {
    let mut field = members_field(
      named("s", "BTreeSet<[u8; r#N]>"),
      SetShape::new(),
      &[],
      false,
    );
    for &row in SetRow::ALL {
      field
        .families_mut()
        .members_mut()
        .row_mut(row)
        .set_enabled(row == SetRow::Insert);
    }
    field
  };
  let subject = if kind == "map" {
    "BTreeMap<u8, Tag<2>>"
  } else {
    "BTreeSet<[u8; N]>"
  };
  let (shape, slot) = if kind == "map" {
    ("Mapping", "Value")
  } else {
    ("Set", "Member")
  };
  let predicate = if binder {
    format!("{subject}: for<'a> ::vitrina::{shape}<{slot} = Id<'a, T>>")
  } else {
    format!("{subject}: ::vitrina::{shape}<{slot} = T>")
  };
  let predicate: WherePredicate = syn::parse_str(&predicate).unwrap();
  let mut generics: Generics = parse_quote!(<T: ?Sized>);
  match scope {
    "item" => generics.make_where_clause().predicates.push(predicate),
    "field" => {
      field.set_bounds(vec![predicate]);
    }
    "row" if kind == "map" => {
      field
        .families_mut()
        .map_mut()
        .row_mut(MapRow::Insert)
        .common_mut()
        .set_bounds(vec![predicate]);
    }
    "row" => {
      field
        .families_mut()
        .members_mut()
        .row_mut(SetRow::Insert)
        .common_mut()
        .set_bounds(vec![predicate]);
    }
    _ => unreachable!(),
  }
  model(vec![field]).with_generics(generics)
}

#[test]
fn const_subject_equalities_are_read_in_each_scope() {
  for kind in ["map", "set"] {
    for scope in ["item", "field", "row"] {
      let item = const_equality_model(kind, scope, false)
        .emit_item()
        .unwrap();
      let text = super::common::pretty(item);
      assert!(
        text.contains("T: ::core::marker::Sized"),
        "{kind} {scope}: {text}"
      );
      if kind == "map" {
        assert!(text.contains("Tag<{ (2) }>"), "original syntax: {text}");
      } else {
        assert!(text.contains("r#N"), "original syntax: {text}");
      }
    }
  }
}

#[test]
fn const_subjects_refuse_only_equalities_with_a_read_binder() {
  for kind in ["map", "set"] {
    for scope in ["item", "field", "row"] {
      let err = const_equality_model(kind, scope, true)
        .emit_item()
        .unwrap_err();
      let (word, item) = if kind == "map" {
        (vitrina_codegen::ShapeWord::Map, "value")
      } else {
        (vitrina_codegen::ShapeWord::Members, "member")
      };
      assert_eq!(
        err.rule(),
        &Rule::ExplicitBinderInShape(word, item),
        "{kind} {scope}"
      );
    }
  }

  let field = members_field(
    named("s", "BTreeSet<[u8; ::m::N]>").with_bounds(vec![
      parse_quote!(BTreeSet<[u8; m::N]>: for<'a> ::vitrina::Set<Member = Id<'a, T>>),
    ]),
    SetShape::new(),
    &[SetRow::Insert],
    false,
  );
  let item = model(vec![field])
    .with_generics(parse_quote!(<T: ?Sized>))
    .emit_item()
    .unwrap();
  assert!(!super::common::pretty(item).contains("T: ::core::marker::Sized"));
}

#[test]
fn const_spellings_match_own_map_and_set_projections() {
  let mut s = members_field(
    named("s", "BTreeSet<[u8; r#N]>"),
    SetShape::new()
      .with_singular(ident("member"))
      .with_member(ty("::vitrina::Member<BTreeSet<[u8; N]>>")),
    &[],
    false,
  );
  for &row in SetRow::ALL {
    s.families_mut()
      .members_mut()
      .row_mut(row)
      .set_enabled(row == SetRow::Insert);
  }
  let mut m = map_field(
    named("m", "BTreeMap<u8, Tag<{(2)}>>").with_bounds(vec![
      parse_quote!(BTreeMap<u8, Tag<2>>: ::vitrina::Mapping<Value = T>),
    ]),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_value(ty("::vitrina::Value<BTreeMap<u8, Tag<2>>>")),
    &[],
    false,
  );
  for &row in MapRow::ALL {
    m.families_mut()
      .map_mut()
      .row_mut(row)
      .set_enabled(row == MapRow::Insert);
  }
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<fn(&T)>"),
    |f| f.with_skip_all(true),
  );
  let mut tree = model(vec![s, m, marker]).with_generics(parse_quote!(<T: ?Sized>));
  tree.defaults_mut().map_mut().set_take(false);
  tree.defaults_mut().members_mut().set_take(false);
  let text = golden("const_spellings_match_own_map_and_set_projections", &tree);
  assert!(!text.contains("Member ="));
  assert!(!text.contains("Value = ::vitrina::"));
  assert!(text.contains("T: ::core::marker::Sized"));
  assert!(text.contains("r#N"));
}

fn r6_equality_model(
  map: bool,
  storage: &str,
  equality: &str,
  stated: bool,
  binder: bool,
  generics: Generics,
) -> StructModel {
  let (field_type, subject, trait_name, associated) = if map {
    (
      format!("BTreeMap<u8, {storage}>"),
      format!("BTreeMap<u8, {equality}>"),
      "Mapping",
      "Value",
    )
  } else {
    (
      format!("BTreeSet<{storage}>"),
      format!("BTreeSet<{equality}>"),
      "Set",
      "Member",
    )
  };
  let binder_text = if binder { "for<'a> " } else { "" };
  let predicate: WherePredicate = syn::parse_str(&format!(
    "{subject}: {binder_text}::vitrina::{trait_name}<{associated} = T>"
  ))
  .unwrap();
  let field = if map {
    let mut shape = MapShape::new();
    if stated {
      shape.set_value(ty(&format!("::vitrina::Value<{field_type}>")));
    }
    let mut field = map_field(named("data", &field_type), shape, &[], true);
    for &row in MapRow::ALL {
      field
        .families_mut()
        .map_mut()
        .row_mut(row)
        .set_enabled(row == MapRow::Insert);
    }
    field
      .families_mut()
      .map_mut()
      .row_mut(MapRow::Insert)
      .common_mut()
      .set_bounds(vec![predicate]);
    field
  } else {
    let mut shape = SetShape::new();
    if stated {
      shape.set_member(ty(&format!("::vitrina::Member<{field_type}>")));
    }
    let mut field = members_field(named("data", &field_type), shape, &[], true);
    for &row in SetRow::ALL {
      field
        .families_mut()
        .members_mut()
        .row_mut(row)
        .set_enabled(row == SetRow::Insert);
    }
    field
      .families_mut()
      .members_mut()
      .row_mut(SetRow::Insert)
      .common_mut()
      .set_bounds(vec![predicate]);
    field
  };
  model(vec![field]).with_generics(generics)
}

fn without_whitespace(text: &str) -> String {
  text
    .chars()
    .filter(|character| !character.is_whitespace())
    .collect()
}

fn table_projection_bound(map: bool, storage: &str) -> String {
  let storage = without_whitespace(storage);
  if map {
    format!("::vitrina::Value<BTreeMap<u8,{storage}>>:::core::marker::Sized")
  } else {
    format!("::vitrina::Member<BTreeSet<{storage}>>:::core::marker::Sized")
  }
}

#[test]
fn concrete_table_storage_reads_equalities_without_false_dependencies() {
  for map in [false, true] {
    for (storage, equality) in [
      ("[u8; !(usize::MAX)]", "[u8; !usize::MAX]"),
      ("[u8; crate::T]", "[u8; crate::T]"),
      ("[u8; zero(2,)]", "[u8; zero(2)]"),
    ] {
      for stated in [false, true] {
        let tree = r6_equality_model(
          map,
          storage,
          equality,
          stated,
          false,
          parse_quote!(<T: ?Sized>),
        );
        let text = super::common::pretty(tree.emit_item().unwrap());
        assert!(text.contains("T: ::core::marker::Sized"), "{text}");
        assert!(
          !without_whitespace(&text).contains(&table_projection_bound(map, storage)),
          "{text}"
        );
        // `clear`, `without` and `take` must not invent bounds on concrete storage.
        assert!(!text.contains(": ::core::default::Default,"), "{text}");
      }
    }
  }
}

#[test]
fn table_binders_follow_the_same_storage_classification_as_emission() {
  for map in [false, true] {
    for stated in [false, true] {
      for storage in ["[u8; !(usize::MAX)]", "[u8; crate::T]"] {
        let tree = r6_equality_model(
          map,
          storage,
          storage,
          stated,
          true,
          parse_quote!(<T: ?Sized>),
        );
        let err = tree.emit_item().unwrap_err();
        let expected = if map {
          Rule::ExplicitBinderInShape(ShapeWord::Map, "value")
        } else {
          Rule::ExplicitBinderInShape(ShapeWord::Members, "member")
        };
        assert_eq!(err.rule(), &expected);
      }
    }
    for stated in [false, true] {
      let tree = r6_equality_model(
        map,
        "[u8; N]",
        "[u8; N]",
        stated,
        true,
        parse_quote!(<T: ?Sized, const N: usize>),
      );
      let text = super::common::pretty(tree.emit_item().unwrap());
      assert!(
        without_whitespace(&text).contains(&table_projection_bound(map, "[u8; N]")),
        "{text}"
      );
    }
  }
}

#[test]
fn table_projections_match_macro_paths_and_call_commas() {
  for (storage, equivalent) in [
    ("[u8; r#n!()]", "[u8; n!()]"),
    ("r#piece!()", "piece!()"),
    ("[u8; count(2,)]", "[u8; count(2)]"),
    ("[u8; Meter(0).count(2,)]", "[u8; Meter(0).count(2)]"),
  ] {
    for map in [false, true] {
      let (field_type, projection) = if map {
        (
          format!("BTreeMap<u8, {storage}>"),
          format!("::vitrina::Value<BTreeMap<u8, {equivalent}>>"),
        )
      } else {
        (
          format!("BTreeSet<{storage}>"),
          format!("::vitrina::Member<BTreeSet<{equivalent}>>"),
        )
      };
      let field = if map {
        map_field(
          named("data", &field_type),
          MapShape::new().with_value(ty(&projection)),
          &[MapRow::Insert],
          false,
        )
      } else {
        members_field(
          named("data", &field_type),
          SetShape::new().with_member(ty(&projection)),
          &[SetRow::Insert],
          false,
        )
      };
      let text = super::common::pretty(model(vec![field]).emit_item().unwrap());
      assert!(
        !text.contains("Member =") && !text.contains("Value ="),
        "{text}"
      );
    }
    let field = map_field(
      named("data", &format!("BTreeMap<u8, {storage}>")),
      MapShape::new().with_key(ty(&format!("::vitrina::Value<BTreeMap<u8, {equivalent}>>"))),
      &[MapRow::Insert],
      false,
    );
    assert_eq!(
      model(vec![field]).emit_item().unwrap_err().rule(),
      &Rule::CrossedProjection("key")
    );
  }
}

#[test]
fn macro_path_normalization_exposes_scoped_binders_without_item_parameters() {
  for map in [false, true] {
    for stated in [false, true] {
      let mut tree = r6_equality_model(
        map,
        "[u8; r#n!()]",
        "[u8; n!()]",
        stated,
        true,
        Generics::default(),
      );
      // Keep the bound well-formed without an item parameter; the binder itself is the refusal.
      let predicate: WherePredicate = if map {
        parse_quote!(BTreeMap<u8, [u8; n!()]>: for<'a> ::vitrina::Mapping<Value = [u8; 2]>)
      } else {
        parse_quote!(BTreeSet<[u8; n!()]>: for<'a> ::vitrina::Set<Member = [u8; 2]>)
      };
      let field = &mut tree.fields_mut()[0];
      if map {
        field
          .families_mut()
          .map_mut()
          .row_mut(MapRow::Insert)
          .common_mut()
          .set_bounds(vec![predicate]);
      } else {
        field
          .families_mut()
          .members_mut()
          .row_mut(SetRow::Insert)
          .common_mut()
          .set_bounds(vec![predicate]);
      }
      let expected = if map {
        Rule::ExplicitBinderInShape(ShapeWord::Map, "value")
      } else {
        Rule::ExplicitBinderInShape(ShapeWord::Members, "member")
      };
      assert_eq!(tree.emit_item().unwrap_err().rule(), &expected);
    }
  }
}

#[test]
fn concrete_tables_with_negation_and_qualified_constants_use_equalities() {
  let mut s = members_field(
    named("s", "BTreeSet<[u8; !(usize::MAX)]>"),
    SetShape::new().with_singular(ident("tag")),
    SetRow::ALL,
    true,
  );
  s.families_mut()
    .members_mut()
    .row_mut(SetRow::Insert)
    .common_mut()
    .set_bounds(vec![
      parse_quote!(BTreeSet<[u8; !usize::MAX]>: ::vitrina::Set<Member = T>),
    ]);
  let mut m = map_field(
    named("m", "BTreeMap<u8, [u8; limits::T]>"),
    MapShape::new().with_singular(ident("entry")),
    MapRow::ALL,
    true,
  );
  m.families_mut()
    .map_mut()
    .row_mut(MapRow::Insert)
    .common_mut()
    .set_bounds(vec![
      parse_quote!(BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping<Value = T>),
    ]);
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<fn(&T)>"),
    |f| f.with_skip_all(true),
  );
  let text = golden(
    "concrete_tables_with_negation_and_qualified_constants_use_equalities",
    &model(vec![s, m, marker]).with_generics(parse_quote!(<T: ?Sized>)),
  );
  assert_eq!(text.matches("T: ::core::marker::Sized,").count(), 2);
  assert!(
    !text.contains("::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>: ::core::marker::Sized")
  );
}

#[test]
fn parenthesized_trait_arguments_bound_nonfinal_elements() {
  let cases = [
    ("first", "A", "Fn(T, u8)"),
    ("middle", "B", "FnMut(u8, T, u16)"),
    ("once", "C", "FnOnce(T, u8)"),
    ("alias", "D", "Callback(T, u8)"),
    ("last", "E", "Fn(u8, T)"),
    ("nested", "F", "Fn(u8, [T; 2]) -> [T; 2]"),
  ];
  let mut fields = Vec::new();
  for (name, storage, signature) in cases {
    let stated = ty(&format!("Box<dyn {signature}>"));
    let mut field = map_field(
      named(name, storage),
      MapShape::new()
        .with_singular(ident(name))
        .with_value(stated),
      &[],
      false,
    );
    for &row in MapRow::ALL {
      field
        .families_mut()
        .map_mut()
        .row_mut(row)
        .set_enabled(row == MapRow::Insert);
    }
    fields.push(field);
  }
  let mut bare = map_field(
    named("bare", "G"),
    MapShape::new()
      .with_singular(ident("bare"))
      .with_value(ty("fn(T, u8)")),
    &[],
    false,
  );
  for &row in MapRow::ALL {
    bare
      .families_mut()
      .map_mut()
      .row_mut(row)
      .set_enabled(row == MapRow::Insert);
  }
  fields.push(bare);
  fields.push(with_families(
    named("marker", "::core::marker::PhantomData<fn(&T)>"),
    |f| f.with_skip_all(true),
  ));
  let generics: Generics = parse_quote!(<T: ?Sized, A, B, C, D, E, F, G>);
  let text = golden(
    "parenthesized_trait_arguments_bound_nonfinal_elements",
    &model(fields).with_generics(generics),
  );
  // Four non-final parameters and the nested array need `T: Sized`; the final argument and the
  // bare function pointer do not.
  assert_eq!(text.matches("        T: ::core::marker::Sized,").count(), 5);
}

#[test]
fn equality_bounds_keep_the_original_types_and_closed_binders() {
  let mut m = map_field(
    named("m", "BTreeMap<u8, Box<dyn Fn(u8)>>").with_bounds(vec![
      parse_quote!(BTreeMap<u8, Box<dyn Fn(u8)>>: ::vitrina::Mapping<Value = Box<dyn Fn(T)>>),
    ]),
    MapShape::new().with_singular(ident("entry")),
    &[],
    false,
  );
  for &row in MapRow::ALL {
    m.families_mut()
      .map_mut()
      .row_mut(row)
      .set_enabled(row == MapRow::Insert);
  }
  let mut s = members_field(
    named("s", "BTreeSet<u8>"),
    SetShape::new().with_singular(ident("member")),
    &[],
    false,
  );
  for &row in SetRow::ALL {
    s.families_mut()
      .members_mut()
      .row_mut(row)
      .set_enabled(row == SetRow::Insert);
  }
  s.families_mut()
    .members_mut()
    .row_mut(SetRow::Insert)
    .common_mut()
    .set_bounds(vec![
      parse_quote!(BTreeSet<u8>: ::vitrina::Set<Member = r#type>),
    ]);
  let mut n = members_field(
    named("n", "BTreeSet<for<'a> fn([W<'a, u8>; 2])>")
      .with_bounds(vec![parse_quote!(BTreeSet<for<'a> fn([W<'a, u8>; 2])>:
        ::vitrina::Set<Member = for<'a> fn([W<'r#a, T>; 2])>)]),
    SetShape::new().with_singular(ident("function")),
    &[],
    false,
  );
  for &row in SetRow::ALL {
    n.families_mut()
      .members_mut()
      .row_mut(row)
      .set_enabled(row == SetRow::Insert);
  }
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<fn(&T, &r#type)>"),
    |f| f.with_skip_all(true),
  );
  let generics: Generics = parse_quote!(<T: ?Sized, r#type: ?Sized>);
  let text = golden(
    "equality_bounds_keep_the_original_types_and_closed_binders",
    &model(vec![m, s, n, marker]).with_generics(generics),
  );
  assert!(text.contains("Box<dyn Fn(T)>: ::core::marker::Sized"));
  assert!(text.contains("r#type: ::core::marker::Sized"));
  assert!(text.contains("(for<'a> fn([W<'r#a, T>; 2])): ::core::marker::Sized"));
  assert!(!text.contains("W<'r#a, T>: ::core::marker::Sized"));
}

#[test]
fn equalities_keep_original_rhs_at_every_scope_and_for_lookup_traits() {
  for (kind, predicate) in [
    (
      "map",
      "BTreeMap<u8, u8>: ::vitrina::Mapping<Value = Box<dyn Fn(T)>>",
    ),
    (
      "map",
      "BTreeMap<u8, u8>: ::vitrina::MapLookup<str, Value = Box<dyn Fn(T)>>",
    ),
    ("set", "BTreeSet<u8>: ::vitrina::Set<Member = r#type>"),
    (
      "set",
      "BTreeSet<u8>: ::vitrina::SetLookup<str, Member = r#type>",
    ),
  ] {
    let predicate: syn::WherePredicate = syn::parse_str(predicate).unwrap();
    for scope in ["item", "field", "row"] {
      let mut field = if kind == "map" {
        let mut field = map_field(named("m", "BTreeMap<u8, u8>"), MapShape::new(), &[], false);
        for &row in MapRow::ALL {
          field
            .families_mut()
            .map_mut()
            .row_mut(row)
            .set_enabled(row == MapRow::Get);
        }
        field
      } else {
        let mut field = members_field(named("s", "BTreeSet<u8>"), SetShape::new(), &[], false);
        for &row in SetRow::ALL {
          field
            .families_mut()
            .members_mut()
            .row_mut(row)
            .set_enabled(row == SetRow::Insert);
        }
        field
      };
      let mut generics: Generics = parse_quote!(<T: ?Sized, r#type: ?Sized>);
      match scope {
        "item" => generics
          .make_where_clause()
          .predicates
          .push(predicate.clone()),
        "field" => {
          field.set_bounds(vec![predicate.clone()]);
        }
        "row" if kind == "map" => {
          field
            .families_mut()
            .map_mut()
            .row_mut(MapRow::Get)
            .common_mut()
            .set_bounds(vec![predicate.clone()]);
        }
        "row" => {
          field
            .families_mut()
            .members_mut()
            .row_mut(SetRow::Insert)
            .common_mut()
            .set_bounds(vec![predicate.clone()]);
        }
        _ => unreachable!(),
      }
      let item = model(vec![field])
        .with_generics(generics)
        .emit_item()
        .unwrap();
      let text = super::common::pretty(item);
      let expected = if kind == "map" {
        "Box<dyn Fn(T)>: ::core::marker::Sized"
      } else {
        "r#type: ::core::marker::Sized"
      };
      assert!(text.contains(expected), "{scope}: {text}");
    }
  }
}

#[test]
fn projections_match_grouped_lengths_raw_and_elided_lifetimes() {
  let s = members_field(
    named("s", "BTreeSet<[T; (2)]>"),
    SetShape::new()
      .with_singular(ident("member"))
      .with_member(ty("::vitrina::Member<BTreeSet<[T; 2]>>")),
    SetRow::ALL,
    false,
  );
  let words = map_field(
    named("words", "BTreeMap<&'r#a str, u8>"),
    MapShape::new()
      .with_singular(ident("word"))
      .with_value(ty("::vitrina::Value<BTreeMap<&'a str, u8>>")),
    MapRow::ALL,
    false,
  );
  let functions = members_field(
    named("functions", "BTreeSet<fn(&str)>"),
    SetShape::new()
      .with_singular(ident("function"))
      .with_member(ty("::vitrina::Member<BTreeSet<fn(&'_ str)>>")),
    SetRow::ALL,
    false,
  );
  let generics: Generics = parse_quote!(<'a, T>);
  let text = golden(
    "projections_match_grouped_lengths_raw_and_elided_lifetimes",
    &model(vec![s, words, functions]).with_generics(generics),
  );
  assert!(!text.contains("Member ="));
  assert!(!text.contains("Value ="));
}
