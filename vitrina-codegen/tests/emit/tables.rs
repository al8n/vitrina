//! The `map` and `members` tables: each test builds a model, checks its golden, and says what the
//! text must show. `tests/compiled.rs` compiles the same files and calls every method they define.

use syn::{Generics, parse_quote};
use vitrina_codegen::{
  ClearSpec, Families, Family, FieldModel, FieldShape, MapRow, MapShape, SetRow, SetShape,
  WithoutSpec,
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
  // `clear`, `without` and `take` under each word. A row carries no clause but a lookup's.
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
    ") -> ::core::option::Option<&u32>\n    where\n        F: ::vitrina::MapLookup<__VitrinaI>,\n    {",
    "pub fn get_score_mut<__VitrinaI: ?::core::marker::Sized>(",
    "pub fn contains_score<__VitrinaI: ?::core::marker::Sized>(",
    "#[must_use]\n    pub fn with_score(",
    "pub fn scores_extend(",
    "__vitrina_iter: impl ::core::iter::IntoIterator<Item = (String, u32)>,",
    "pub fn remove_score<__VitrinaI: ?::core::marker::Sized>(",
    "pub fn scores_retain(",
    "pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(",
    "G: ::vitrina::SetLookup<__VitrinaI>,",
    "pub fn insert_tag(&mut self, __vitrina_member: String) -> ::core::primitive::bool {",
    "#[must_use]\n    pub fn with_tag(mut self, __vitrina_member: String) -> Self {",
    "pub fn tags_len(&self) -> ::core::primitive::usize {",
  ] {
    assert!(text.contains(part), "{part}");
  }
  // On a concrete field the impl answers for the type: no clause but a lookup's own.
  assert!(!text.contains("F: ::vitrina::Mapping"));
  assert!(!text.contains("G: ::vitrina::Set,"));
  assert!(!text.contains("Value = "));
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
    "HashMap<K, V>: ::vitrina::Mapping<Key = K, Value = V>,\n        Self: ::core::marker::Sized,",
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
}
