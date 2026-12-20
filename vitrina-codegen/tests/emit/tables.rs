//! The `map` and `members` tables: each test builds a model, checks its golden, and says what the
//! text must show. `tests/compiled.rs` compiles the same files and calls every method they define.

use syn::{Generics, WherePredicate, parse_quote};
use vitrina_codegen::{
  ClearSpec, Families, Family, FieldModel, FieldShape, MapRow, MapShape, OptionCollection,
  OptionMapRow, OptionSetRow, OptionVecRow, SetRow, SetShape, StructModel, VecKey, VecShape,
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

fn only_map_rows(field: FieldModel, shape: MapShape, rows: &[MapRow]) -> FieldModel {
  let mut field = map_field(field, shape, rows, false);
  field.families_mut().push_skip(Family::Take);
  let table = field.families_mut().map_mut();
  for &row in MapRow::ALL {
    table.row_mut(row).set_enabled(rows.contains(&row));
  }
  field
}

fn only_members_rows(field: FieldModel, shape: SetShape, rows: &[SetRow]) -> FieldModel {
  let mut field = members_field(field, shape, rows, false);
  field.families_mut().push_skip(Family::Take);
  let table = field.families_mut().members_mut();
  for &row in SetRow::ALL {
    table.row_mut(row).set_enabled(rows.contains(&row));
  }
  field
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
  // `clear`, `without` and `take` under each word. Each stated type is checked against the
  // corresponding projection, so a by-value argument cannot coerce to a different type.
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
  let compact = without_whitespace(&text);
  for part in [
    "pubfnclear_scores(",
    "pubfnwithout_scores(",
    "pubfntake_scores(",
    "pubfnget_score<",
    "pubfnget_score_mut<",
    "pubfncontains_score<",
    "pubfninsert_score(",
    "pubfnwith_score(",
    "pubfnscores_extend(",
    "pubfnremove_score<",
    "pubfnscores_retain(",
    "pubfnclear_tags(",
    "pubfnwithout_tags(",
    "pubfntake_tags(",
    "pubfntags_len(",
    "pubfntags_is_empty(",
    "pubfncontains_tag<",
    "pubfninsert_tag(",
    "pubfnwith_tag(",
    "pubfntags_extend(",
    "pubfnremove_tag<",
    "pubfntags_retain(",
    "Witness<String,Out=::vitrina::Key<F>",
    "Witness<u32,Out=::vitrina::Value<F>",
    "Witness<String,Out=::vitrina::Member<G>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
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
  // Fields naming item parameters carry shape or lookup clauses. Their stated types are checked
  // against each associated projection through separate witnesses.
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
  let compact = without_whitespace(&text);
  for part in [
    "HashMap<K,V>:::vitrina::Mapping",
    "HashMap<K,V>:::vitrina::MapLookup<__VitrinaI>",
    "BTreeSet<K>:::vitrina::Set",
    "Witness<K,Out=::vitrina::Key<HashMap<K,V>>",
    "Witness<V,Out=::vitrina::Value<HashMap<K,V>>",
    "Witness<K,Out=::vitrina::Member<BTreeSet<K>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
}

#[test]
fn table_stated_types_accept_equal_lifetimes() {
  let map = only_map_rows(
    named("map", "M"),
    MapShape::new()
      .with_singular(ident("entry"))
      .with_key(ty("::vitrina::Value<M>")),
    &[MapRow::Insert],
  );
  let set = only_members_rows(
    named("set", "BTreeSet<&'static str>"),
    SetShape::new()
      .with_singular(ident("member"))
      .with_member(ty("&'a str")),
    &[SetRow::Insert],
  );
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<(&'a (), &'b ())>"),
    |f| f.with_skip_all(true),
  );
  let generics = parse_quote!(<'a, 'b, M: ::vitrina::Mapping<Key = &'a str, Value = &'b str>>);
  let text = golden(
    "table_stated_types_accept_equal_lifetimes",
    &model(vec![map, set, marker]).with_generics(generics),
  );
  let compact = without_whitespace(&text);
  for part in [
    "Witness<::vitrina::Value<M>,Out=::vitrina::Key<M>>",
    "Witness<&'astr,Out=::vitrina::Member<BTreeSet<&'staticstr>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  // No parameter is declared `?Sized`, so the trait's declaration proves each projection `Sized`,
  // and no row writes a sizing witness.
  assert!(!compact.contains("Via<"));
}

#[test]
fn table_references_preserve_outlives_requirements() {
  let direct = only_map_rows(
    named("direct", "M"),
    MapShape::new()
      .with_singular(ident("direct"))
      .with_value(ty("&'a T")),
    &[MapRow::Len, MapRow::Insert],
  );
  let nested = only_map_rows(
    named("nested", "N"),
    MapShape::new()
      .with_singular(ident("nested"))
      .with_value(ty("(&'a T, &'a T, &'a &'b T)")),
    &[MapRow::Insert],
  );
  let callback = only_map_rows(
    named("callback", "C"),
    MapShape::new()
      .with_singular(ident("callback"))
      .with_value(ty("fn(&'static T)")),
    &[MapRow::Insert],
  );
  let free = only_map_rows(
    named("free", "F"),
    MapShape::new()
      .with_singular(ident("free"))
      .with_value(ty("fn(&'a T)")),
    &[MapRow::Insert],
  );
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<(&'a (), &'b (), T)>"),
    |f| f.with_skip_all(true),
  );
  let text = golden(
    "table_references_preserve_outlives_requirements",
    &model(vec![direct, nested, callback, free, marker])
      .with_generics(parse_quote!(<'a, 'b, T, M, N, C, F>)),
  );
  let method = |name: &str| {
    text
      .split(&format!("pub fn {name}("))
      .nth(1)
      .unwrap()
      .split("pub fn ")
      .next()
      .unwrap()
  };
  let direct = without_whitespace(method("insert_direct"));
  let nested = without_whitespace(method("insert_nested"));
  let callback = without_whitespace(method("insert_callback"));
  let free = without_whitespace(method("insert_free"));
  let len = without_whitespace(method("direct_len"));
  assert_eq!(direct.matches(",T:'a,").count(), 1);
  assert_eq!(nested.matches(",T:'a,").count(), 1);
  assert_eq!(nested.matches(",&'bT:'a,").count(), 1);
  assert_eq!(nested.matches(",T:'b,").count(), 1);
  assert_eq!(callback.matches(",T:'static,").count(), 1);
  assert_eq!(free.matches(",T:'a,").count(), 1);
  assert!(!len.contains("T:'a"));
  assert!(!len.contains("T:'b"));
  assert!(!len.contains("T:'static"));
}

#[test]
fn table_reference_bounds_do_not_escape_signature_binders() {
  for (stated, forbidden) in [
    ("fn(&T)", "T:'_"),
    ("fn(&'a &'_ T)", "&'_T:'a"),
    ("fn(&'a Wrapper<'_, T>)", "Wrapper<'_,T>:'a"),
    ("fn(&'a Wrapper)", "Wrapper:'a"),
  ] {
    let field = only_map_rows(
      named("map", "M"),
      MapShape::new().with_value(ty(stated)),
      &[MapRow::Insert],
    );
    let tree = model(vec![field]).with_generics(parse_quote!(<'a, T, M>));
    let text = super::common::pretty(tree.emit_item().unwrap());
    assert!(
      !without_whitespace(&text).contains(forbidden),
      "{stated} emitted an escaping bound: {text}"
    );
  }
}

#[test]
fn map_and_members_rows_on_a_non_null_key() {
  // A generated tree's key: the non-null form of a bounded parameter, `K::NonNull`.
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
  let compact = without_whitespace(&text);
  for part in [
    "impl<K:::vitrina::Nullness<Scope>,V>S<K,V>",
    "Witness<K::NonNull,Out=::vitrina::Key<HashMap<K::NonNull,V>>",
    "Witness<V,Out=::vitrina::Value<HashMap<K::NonNull,V>>",
    "Witness<K::NonNull,Out=::vitrina::Member<BTreeSet<K::NonNull>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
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
  let compact = without_whitespace(&text);
  for part in [
    "HashMap<&'astr,u32>:::vitrina::Mapping",
    "Witness<&'astr,Out=::vitrina::Key<HashMap<&'astr,u32>>",
    "Witness<u32,Out=::vitrina::Value<HashMap<&'astr,u32>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
}

#[test]
fn map_and_members_rows_bound_sized_every_type_they_name() {
  // `B: Set<Member = T>` with `T: ?Sized`: `Member<B>` is `T`. Each row that holds a key, value or
  // member by value bounds it `Sized`, so the struct is a type for an unsized `T`, and each row
  // exists for a sized one. A lookup and `retain` hold them behind references and need no bound.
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
  let compact = without_whitespace(&text);
  for part in [
    "Via<::vitrina::Member<B>,(Self,)>:::core::marker::Sized",
    "Via<::vitrina::Key<M>,(::vitrina::__private::KeyCtx<Self>",
    "Via<::vitrina::Value<M>,(::vitrina::__private::ValueCtx<Self>",
    "B:::vitrina::SetLookup<__VitrinaI>",
    "M:::vitrina::MapLookup<__VitrinaI>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  assert_eq!(
    compact
      .matches("Via<::vitrina::Member<B>,(Self,)>:::core::marker::Sized")
      .count(),
    3
  );
  assert!(!compact.contains("Witness<"));
  for method in [
    "insert_tag",
    "with_tag",
    "tags_extend",
    "insert_entry",
    "with_entry",
    "index_extend",
    "remove_entry",
  ] {
    assert!(method_text(&text, method).contains("Via<"), "{method}");
  }
  for method in [
    "tags_retain",
    "contains_tag",
    "remove_tag",
    "get_entry",
    "get_entry_mut",
    "contains_entry",
    "index_retain",
  ] {
    assert!(!method_text(&text, method).contains("Via<"), "{method}");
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<T,Out=::vitrina::Member<B>",
    "Witness<K,Out=::vitrina::Key<M>",
    "Witness<V,Out=::vitrina::Value<M>",
    "Via<::vitrina::Member<B>,(Self,)>:::core::marker::Sized",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  assert_eq!(
    compact
      .matches("Witness<T,Out=::vitrina::Member<B>")
      .count(),
    4
  );
  assert_eq!(
    compact.matches("Witness<K,Out=::vitrina::Key<M>").count(),
    4
  );
  assert_eq!(
    compact.matches("Witness<V,Out=::vitrina::Value<M>").count(),
    7
  );
}

#[test]
fn stated_own_projections_use_witnesses() {
  // Stated projections include qualified paths and aliases, with alternate field spellings.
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<::vitrina::Value<M>,Out=::vitrina::Value<M>",
    "Witness<<Mas::vitrina::Mapping>::Key,Out=::vitrina::Key<M>",
    "Witness<::vitrina::Member<C>,Out=::vitrina::Member<C>",
    "Witness<u32,Out=::vitrina::Key<N>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
}

#[test]
fn concrete_storage_binds_a_stated_type_that_names_a_parameter() {
  // The storage is concrete while the stated value and member name a parameter. Their witness
  // predicates make the methods available where that parameter equals the associated type.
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<T,Out=::vitrina::Value<HashMap<String,usize>>",
    "Witness<T,Out=::vitrina::Member<BTreeSet<usize>>",
    "Witness<String,Out=::vitrina::Key<HashMap<String,usize>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
}

#[test]
fn another_traits_projection_is_checked_by_witness() {
  // A projection through another trait is checked against the runtime's associated type.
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<<Masother::Mapping>::Value,Out=::vitrina::Value<M>",
    "M:other::Mapping",
    "M:::vitrina::MapLookup<__VitrinaI>",
  ] {
    assert!(compact.contains(part), "missing {part}");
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<[T;2],Out=::vitrina::Value<M>",
    "Witness<[T;2],Out=::vitrina::Member<B>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  assert_eq!(compact.matches("T:::core::marker::Sized").count(), 11);
}

#[test]
fn concrete_storage_preserves_user_equalities() {
  // The where-clause equates concrete storage projections with `?Sized` parameters. The user
  // predicates stay intact and each row's witness bounds its own projection.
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
  let compact = without_whitespace(&text);
  for part in [
    "BTreeMap<u8,u8>:::vitrina::Mapping<Value=V>",
    "BTreeSet<u8>:::vitrina::Set<Member=T>",
    "Via<::vitrina::Value<BTreeMap<u8,u8>>",
    "Via<::vitrina::Member<BTreeSet<u8>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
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
  let compact = without_whitespace(&text);
  for part in [
    "Via<::vitrina::Key<BTreeMap<&'astr,u32>>",
    "Via<::vitrina::Value<BTreeMap<&'astr,u32>>",
    "Via<::vitrina::Member<BTreeSet<&'astr>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<Box<[T]>,Out=::vitrina::Value<M>",
    "Witness<fn([T;2])->u8,Out=::vitrina::Member<B>",
    "Witness<fn([W<'_,T>;2]),Out=::vitrina::Value<N>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  assert_eq!(compact.matches("T:::core::marker::Sized").count(), 11);
  assert!(!compact.contains("W<'_,T>:::core::marker::Sized"));
}

#[test]
fn a_bound_of_the_field_or_the_row_equates_concrete_storage() {
  // A field bound is carried by every field method; an insert-row bound stays on that row.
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
  let compact = without_whitespace(&text);
  for part in [
    "BTreeMap<String,u8>:::vitrina::Mapping<Value=V>",
    "BTreeSet<u8>:::vitrina::Set<Member=T>",
    "Via<::vitrina::Value<BTreeMap<String,u8>>",
    "Via<::vitrina::Member<BTreeSet<u8>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  assert_eq!(
    compact
      .matches("BTreeSet<u8>:::vitrina::Set<Member=T>")
      .count(),
    1
  );
}

#[test]
fn equivalent_spellings_of_own_projections_use_witnesses() {
  // Rust resolves the equivalent function, path and empty-generic spellings.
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<::vitrina::Member<BTreeSet<fn(T)>>,Out=::vitrina::Member<BTreeSet<fn(T)>>",
    "Witness<<BTreeMap<u32,T>as::vitrina::Mapping>::Value,Out=::vitrina::Value<BTreeMap<u32,T>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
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
fn grouped_const_generic_crossed_projection_is_left_to_rustc() {
  let field = map_field(
    named("m", "BTreeMap<u8, Tag<{(2)}>>"),
    MapShape::new().with_key(ty("::vitrina::Value<BTreeMap<u8, Tag<{2}>>>")),
    &[MapRow::Insert],
    false,
  );
  let text = super::common::pretty(model(vec![field]).emit_item().unwrap());
  assert!(text.contains("::vitrina::__private::Witness"));
  assert!(text.contains("::vitrina::Value<BTreeMap<u8, Tag<{ 2 }>>>"));

  let field = map_field(
    named("m", "BTreeMap<u8, Tag<{(2)}>>"),
    MapShape::new().with_value(ty("::vitrina::Key<BTreeMap<u8, Tag<2>>>")),
    &[MapRow::Insert],
    false,
  );
  let text = super::common::pretty(model(vec![field]).emit_item().unwrap());
  assert!(text.contains("::vitrina::__private::Witness"));
  assert!(text.contains("::vitrina::Key<BTreeMap<u8, Tag<2>>>"));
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
fn const_subject_equalities_are_preserved_in_each_scope() {
  for kind in ["map", "set"] {
    for scope in ["item", "field", "row"] {
      let item = const_equality_model(kind, scope, false)
        .emit_item()
        .unwrap();
      let text = super::common::pretty(item);
      assert!(text.contains("= T>"), "{kind} {scope}: {text}");
      assert!(!text.contains("T: ::core::marker::Sized"));
      if kind == "map" {
        assert!(text.contains("Tag<{ (2) }>"), "original syntax: {text}");
      } else {
        assert!(text.contains("r#N"), "original syntax: {text}");
      }
    }
  }
}

#[test]
fn const_subjects_keep_equalities_with_binders() {
  for kind in ["map", "set"] {
    for scope in ["item", "field", "row"] {
      let text =
        super::common::pretty(const_equality_model(kind, scope, true).emit_item().unwrap());
      assert!(text.contains("for<'a>"), "{kind} {scope}: {text}");
      assert!(text.contains("Id<'a, T>"), "{kind} {scope}: {text}");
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<::vitrina::Member<BTreeSet<[u8;N]>>,Out=::vitrina::Member<BTreeSet<[u8;r#N]>>",
    "BTreeMap<u8,Tag<2>>:::vitrina::Mapping<Value=T>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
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

#[test]
fn concrete_table_storage_preserves_equalities_without_scanning_them() {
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
        assert!(text.contains("= T>"), "{text}");
        assert!(!text.contains("T: ::core::marker::Sized"), "{text}");
        assert!(text.contains("::vitrina::__private::Via"), "{text}");
      }
    }
  }
}

#[test]
fn table_binders_in_user_bounds_are_not_inspected() {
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
        let text = super::common::pretty(tree.emit_item().unwrap());
        assert!(text.contains("for<'a>"), "{text}");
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
      assert!(text.contains("for<'a>"), "{text}");
      assert!(text.contains("::vitrina::__private::Via"), "{text}");
    }
  }
}

#[test]
fn table_projection_spellings_are_left_to_rustc() {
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
      assert!(text.contains("::vitrina::__private::Witness"), "{text}");
    }
    let field = map_field(
      named("data", &format!("BTreeMap<u8, {storage}>")),
      MapShape::new().with_key(ty(&format!("::vitrina::Value<BTreeMap<u8, {equivalent}>>"))),
      &[MapRow::Insert],
      false,
    );
    let text = super::common::pretty(model(vec![field]).emit_item().unwrap());
    assert!(text.contains("::vitrina::__private::Witness"), "{text}");
  }
}

#[test]
fn macro_paths_and_scoped_binders_remain_in_user_bounds() {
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
      // Keep the bound well-formed without an item parameter.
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
      let text = super::common::pretty(tree.emit_item().unwrap());
      assert!(text.contains("for<'a>"), "{text}");
      assert!(text.contains("n!()"), "{text}");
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
  let compact = without_whitespace(&text);
  for part in [
    "BTreeSet<[u8;!usize::MAX]>:::vitrina::Set<Member=T>",
    "BTreeMap<u8,[u8;limits::T]>:::vitrina::Mapping<Value=T>",
    "Via<::vitrina::Member<BTreeSet<[u8;!(usize::MAX)]>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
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
  let compact = without_whitespace(&text);
  for part in [
    "Mapping<Value=Box<dynFn(T)>>",
    "Set<Member=r#type>",
    "Set<Member=for<'a>fn([W<'r#a,T>;2])>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  assert!(!compact.contains("W<'r#a,T>:::core::marker::Sized"));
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
        "Box<dyn Fn(T)>"
      } else {
        "r#type"
      };
      assert!(text.contains(expected), "{scope}: {text}");
      assert!(
        !text.contains("T: ::core::marker::Sized"),
        "{scope}: {text}"
      );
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
  let compact = without_whitespace(&text);
  for part in [
    "Witness<::vitrina::Member<BTreeSet<[T;2]>>,Out=::vitrina::Member<BTreeSet<[T;(2)]>>",
    "Witness<::vitrina::Value<BTreeMap<&'astr,u8>>,Out=::vitrina::Value<BTreeMap<&'r#astr,u8>>",
    "Witness<::vitrina::Member<BTreeSet<fn(&'_str)>>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
}

#[test]
fn user_equality_supplies_nested_sized_bound() {
  let mut field = members_field(
    named("entries", "BTreeSet<[u8; 2]>"),
    SetShape::new().with_singular(ident("entry")),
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
    .families_mut()
    .members_mut()
    .row_mut(SetRow::Insert)
    .common_mut()
    .set_bounds(vec![
      parse_quote!(BTreeSet<[u8; 2]>: ::vitrina::Set<Member = [T; 2]>),
      parse_quote!(T: ::core::marker::Sized),
    ]);
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<*const T>"),
    |families| families.with_skip_all(true),
  );
  let text = golden(
    "user_equality_supplies_nested_sized_bound",
    &model(vec![field, marker]).with_generics(parse_quote!(<T: ?Sized>)),
  );
  assert!(text.contains("BTreeSet<[u8; 2]>: ::vitrina::Set<Member = [T; 2]>,"));
  assert!(text.contains("T: ::core::marker::Sized,"));
}

// Storage that writes out a type with a lifetime binder, such as `fn(&str)`, is a documented
// limitation: the stable trait solver reads each written occurrence of it as a distinct type, so a
// row's own storage predicate and a `Mapping` or `Set` predicate of the item, the field or the row
// are two where-clause candidates (E0283, E0284). The goldens below spell the callback through one
// alias, which the modules compiling them define, and the rows keep their predicates.

#[test]
fn callback_storage_through_an_alias_takes_item_and_field_bounds() {
  // `Callback` is `fn(&str)`. Every row of both tables, with `clear`, `without` and `take`, beside
  // the item's `Mapping` and `Set` bounds and a field's `Mapping` equality.
  let entries = map_field(
    named("entries", "BTreeMap<K, Callback>"),
    MapShape::new().with_singular(ident("entry")),
    MapRow::ALL,
    true,
  );
  let slots = only_map_rows(
    named("slots", "BTreeMap<K, Callback>").with_bounds(vec![parse_quote!(
      BTreeMap<K, Callback>: ::vitrina::Mapping<Value = Callback>
    )]),
    MapShape::new()
      .with_singular(ident("slot"))
      .with_key(ty("K"))
      .with_value(ty("Callback")),
    &[MapRow::Get, MapRow::Insert],
  );
  let members = members_field(
    named("members", "BTreeSet<(K, Callback)>"),
    SetShape::new().with_singular(ident("member")),
    SetRow::ALL,
    true,
  );
  let mut generics: Generics = parse_quote!(<K: Ord>);
  let predicates = &mut generics.make_where_clause().predicates;
  predicates.push(parse_quote!(BTreeMap<K, Callback>: ::vitrina::Mapping));
  predicates.push(parse_quote!(BTreeSet<(K, Callback)>: ::vitrina::Set));
  let text = golden(
    "callback_storage_through_an_alias_takes_item_and_field_bounds",
    &model(vec![entries, slots, members]).with_generics(generics),
  );
  let compact = without_whitespace(&text);
  for part in [
    "BTreeMap<K,Callback>:::vitrina::MapLookup<__VitrinaI>",
    "BTreeSet<(K,Callback)>:::vitrina::SetLookup<__VitrinaI>",
    "Witness<Callback,Out=::vitrina::Value<BTreeMap<K,Callback>>",
    "BTreeMap<K,Callback>:::vitrina::Mapping<Value=Callback>",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
}

#[test]
fn callback_storage_through_an_alias_takes_row_bounds() {
  // `N::SIZE` reads the type `N`, whose name the const parameter shares: a const parameter is a
  // value, which no path goes on from, so `arrays` names no parameter and its row writes no
  // `Mapping` beside the row's equality. `copies` has a row bound whose subject is the storage's
  // value, which Rust 1.87 to 1.89 refuse with E0282 when the callback is written out and the item
  // declares a parameter `?Sized`.
  let mut arrays = only_map_rows(
    named("arrays", "BTreeMap<[u8; N::SIZE], Callback>"),
    MapShape::new().with_singular(ident("array")),
    &[MapRow::Insert],
  );
  arrays
    .families_mut()
    .map_mut()
    .row_mut(MapRow::Insert)
    .common_mut()
    .set_bounds(vec![parse_quote!(
      BTreeMap<[u8; N::SIZE], Callback>: ::vitrina::Mapping<Value = T>
    )]);
  let mut copies = only_map_rows(
    named("copies", "BTreeMap<K, Callback>"),
    MapShape::new().with_singular(ident("copy")),
    &[MapRow::Insert],
  );
  copies
    .families_mut()
    .map_mut()
    .row_mut(MapRow::Insert)
    .common_mut()
    .set_bounds(vec![parse_quote!(
      ::vitrina::Value<BTreeMap<K, Callback>>: ::core::marker::Copy
    )]);
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<*const T>"),
    |families| families.with_skip_all(true),
  );
  let text = golden(
    "callback_storage_through_an_alias_takes_row_bounds",
    &model(vec![arrays, copies, marker])
      .with_generics(parse_quote!(<K, T: ?Sized, const N: usize>)),
  );
  let compact = without_whitespace(&text);
  for part in [
    "BTreeMap<[u8;N::SIZE],Callback>:::vitrina::Mapping<Value=T>",
    "BTreeMap<K,Callback>:::vitrina::Mapping,",
    "::vitrina::Value<BTreeMap<K,Callback>>:::core::marker::Copy",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  assert!(!compact.contains("BTreeMap<[u8;N::SIZE],Callback>:::vitrina::Mapping,"));
}

#[test]
fn concrete_callback_storage_through_an_alias_takes_a_field_equality() {
  // `Closed` is `fn(&u8)`. On concrete storage only the lookups write a storage predicate,
  // `MapLookup<__VitrinaI>`, whose supertrait `Mapping` meets the field's equality.
  let closed = map_field(
    named("closed", "BTreeMap<u8, Closed>").with_bounds(vec![parse_quote!(
      BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>
    )]),
    MapShape::new().with_singular(ident("entry")),
    MapRow::ALL,
    true,
  );
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<*const T>"),
    |families| families.with_skip_all(true),
  );
  let text = golden(
    "concrete_callback_storage_through_an_alias_takes_a_field_equality",
    &model(vec![closed, marker]).with_generics(parse_quote!(<T: ?Sized>)),
  );
  let compact = without_whitespace(&text);
  assert_eq!(
    compact
      .matches("BTreeMap<u8,Closed>:::vitrina::MapLookup<__VitrinaI>")
      .count(),
    4
  );
  assert!(!compact.contains("BTreeMap<u8,Closed>:::vitrina::Mapping,"));
}

/// The text of the method `name` in `text`, up to the next method, without whitespace.
fn method_text(text: &str, name: &str) -> String {
  let rest = text
    .split(&format!("pub fn {name}"))
    .nth(1)
    .unwrap_or_else(|| panic!("no method {name}"));
  without_whitespace(rest.split("pub fn ").next().unwrap())
}

#[test]
fn tuple_elements_bound_only_the_part_that_can_be_unsized() {
  // A tuple is `Sized` when its last element is, so a nested tuple that must be `Sized` bounds its
  // last element, `T`, and never the whole tuple: `(&'a T, T): Sized` beside `(&'b T, T): Sized`
  // would leave rustc unable to infer a lifetime (E0282). A reference needs no bound; its
  // referent keeps the outlives requirement.
  let pairs = only_members_rows(
    named("pairs", "B"),
    SetShape::new()
      .with_singular(ident("pair"))
      .with_member(ty("((&'a T, T), (&'b T, T), ())")),
    &[SetRow::Insert],
  );
  let arrays = only_map_rows(
    named("arrays", "M"),
    MapShape::new()
      .with_singular(ident("array"))
      .with_key(ty("[(&'a T, T); 1]"))
      .with_value(ty("[(&'b T, T); 1]")),
    &[MapRow::Insert],
  );
  let marker = with_families(
    named(
      "marker",
      "::core::marker::PhantomData<(&'a (), &'b (), *const T)>",
    ),
    |families| families.with_skip_all(true),
  );
  let text = golden(
    "tuple_elements_bound_only_the_part_that_can_be_unsized",
    &model(vec![pairs, arrays, marker]).with_generics(parse_quote!(<'a, 'b, T: ?Sized, B, M>)),
  );
  for method in ["insert_pair", "insert_array"] {
    let compact = method_text(&text, method);
    assert!(compact.contains(",T:::core::marker::Sized,"), "{method}");
    assert!(
      compact.contains(",T:'a,") && compact.contains(",T:'b,"),
      "{method}"
    );
    for whole in [
      "(&'aT,T):::core",
      "(&'bT,T):::core",
      "&'aT:::core",
      "&'bT:::core",
    ] {
      assert!(!compact.contains(whole), "{method} bounds {whole}");
    }
  }
}

#[test]
fn table_take_goes_through_the_runtime_helper() {
  // `take` on a `map` or `members` field asks for `TakeDefault`, whose one impl covers every
  // `T: Default`, so its clause never repeats the item's own `Default` predicate: written out
  // twice, `fn(&str)` makes them two candidates (E0283). A `vec` field takes as 0.1.0 does.
  let entries = map_field(
    named("entries", "BTreeMap<K, fn(&str)>"),
    MapShape::new().with_singular(ident("entry")),
    &[],
    true,
  );
  let members = members_field(
    named("members", "BTreeSet<(K, fn(&str))>"),
    SetShape::new().with_singular(ident("member")),
    &[],
    true,
  );
  let fixed = map_field(
    named("fixed", "BTreeMap<u8, u8>"),
    MapShape::new().with_singular(ident("fixed")),
    &[],
    false,
  );
  let items = named("items", "Vec<K>").with_shape(FieldShape::Vec(VecShape::new()));
  let mut generics: Generics = parse_quote!(<K: Ord>);
  let predicates = &mut generics.make_where_clause().predicates;
  predicates.push(parse_quote!(BTreeMap<K, fn(&str)>: ::core::default::Default));
  predicates.push(parse_quote!(BTreeSet<(K, fn(&str))>: ::core::default::Default));
  let text = golden(
    "table_take_goes_through_the_runtime_helper",
    &model(vec![entries, members, fixed, items]).with_generics(generics),
  );
  for (method, storage) in [
    ("take_entries", "BTreeMap<K,fn(&str)>"),
    ("take_members", "BTreeSet<(K,fn(&str))>"),
  ] {
    let compact = method_text(&text, method);
    assert!(
      compact.contains(&format!("{storage}:::vitrina::__private::TakeDefault")),
      "{method}"
    );
    assert!(!compact.contains("::core::default::Default"), "{method}");
    assert!(compact.contains("::vitrina::__private::TakeDefault>::take_default("));
  }
  let fixed = method_text(&text, "take_fixed");
  assert!(
    !fixed.contains("where"),
    "concrete storage carries no clause"
  );
  assert!(fixed.contains("::vitrina::__private::TakeDefault>::take_default("));
  let items = method_text(&text, "take_items");
  assert!(items.contains("Vec<K>:::core::default::Default"));
  assert!(items.contains("::core::mem::take("));
}

#[test]
fn negation_and_qualified_constants_name_no_parameter() {
  // `!(usize::MAX)` is a negation, and `self::T` a path whose first segment is no parameter, so
  // neither field names the item's `T`: their rows, `clear`, `without` and `take` write no storage
  // predicate beside the item's own `Mapping`, which on callback storage would be a second
  // candidate (E0283). A lookup still writes `MapLookup`, so the lookups stay off here.
  let field = |name: &str, storage: &str| {
    let mut field = map_field(
      named(name, storage),
      MapShape::new().with_singular(ident(name)),
      &[MapRow::Len, MapRow::IsEmpty],
      true,
    );
    for row in [
      MapRow::Get,
      MapRow::GetMut,
      MapRow::ContainsKey,
      MapRow::Remove,
    ] {
      field
        .families_mut()
        .map_mut()
        .row_mut(row)
        .set_enabled(false);
    }
    field
  };
  let negated = field("negated", "BTreeMap<[u8; !(usize::MAX)], fn(&str)>");
  let qualified = field("qualified", "BTreeMap<[u8; self::T], fn(&str)>");
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<T>"),
    |families| families.with_skip_all(true),
  );
  let mut generics: Generics = parse_quote!(<T>);
  let predicates = &mut generics.make_where_clause().predicates;
  predicates.push(parse_quote!(BTreeMap<[u8; !(usize::MAX)], fn(&str)>: ::vitrina::Mapping));
  predicates.push(parse_quote!(BTreeMap<[u8; self::T], fn(&str)>: ::vitrina::Mapping));
  let text = golden(
    "negation_and_qualified_constants_name_no_parameter",
    &model(vec![negated, qualified, marker]).with_generics(generics),
  );
  for method in [
    "negated_len",
    "negated_is_empty",
    "insert_negated",
    "negated_extend",
    "negated_retain",
    "clear_negated",
    "take_negated",
    "qualified_len",
    "insert_qualified",
    "clear_qualified",
    "take_qualified",
  ] {
    let compact = method_text(&text, method);
    assert!(
      !compact.contains("fn(&str)>:::vitrina::Mapping"),
      "{method}"
    );
    assert!(!compact.contains("__private::TakeDefault,"), "{method}");
  }
}

#[test]
fn table_take_returns_storage_declared_unsized() {
  // A field whose type is a parameter declared `?Sized` takes through `TakeDefault`, which is
  // `Sized` as `Default` is: the clause proves the returned field `Sized`, so the impl compiles for
  // any storage, and `take` exists for a sized one with a default.
  for (name, field, take) in [
    (
      "table_take_returns_map_storage_declared_unsized",
      map_field(
        named("m", "M"),
        MapShape::new().with_singular(ident("entry")),
        MapRow::ALL,
        true,
      ),
      "take_m",
    ),
    (
      "table_take_returns_set_storage_declared_unsized",
      members_field(
        named("m", "M"),
        SetShape::new().with_singular(ident("member")),
        SetRow::ALL,
        true,
      ),
      "take_m",
    ),
  ] {
    let text = golden(
      name,
      &model(vec![field]).with_generics(parse_quote!(<M: ?Sized>)),
    );
    let compact = method_text(&text, take);
    assert!(compact.contains("->M"), "{name}");
    assert!(
      compact.contains("M:::vitrina::__private::TakeDefault"),
      "{name}"
    );
  }
}

#[test]
fn a_labeled_negation_names_no_parameter() {
  // An identifier after an apostrophe is a label or a lifetime: `break 'done !(…)` negates, and
  // names neither a macro nor `N`. The rows write no `Mapping` beside the item's own, which on
  // callback storage would be a second candidate (E0283), and none beside the insert row's bound on
  // `Value<F>`.
  let storage = "BTreeMap<[u8; { 'done: loop { break 'done !(usize::MAX) } }], fn(&str)>";
  let mut labeled = map_field(
    named("labeled", storage),
    MapShape::new().with_singular(ident("labeled")),
    &[
      MapRow::Len,
      MapRow::IsEmpty,
      MapRow::Insert,
      MapRow::With,
      MapRow::Extend,
      MapRow::Retain,
    ],
    true,
  );
  for row in [
    MapRow::Get,
    MapRow::GetMut,
    MapRow::ContainsKey,
    MapRow::Remove,
  ] {
    labeled
      .families_mut()
      .map_mut()
      .row_mut(row)
      .set_enabled(false);
  }
  labeled
    .families_mut()
    .map_mut()
    .row_mut(MapRow::Insert)
    .common_mut()
    .set_bounds(vec![parse_quote!(
      ::vitrina::Value<BTreeMap<[u8; { 'done: loop { break 'done !(usize::MAX) } }], fn(&str)>>:
        ::core::marker::Copy
    )]);
  let mut generics: Generics = parse_quote!(<const N: usize>);
  generics.make_where_clause().predicates.push(parse_quote!(
    BTreeMap<[u8; { 'done: loop { break 'done !(usize::MAX) } }], fn(&str)>: ::vitrina::Mapping
  ));
  let text = golden(
    "a_labeled_negation_names_no_parameter",
    &model(vec![labeled]).with_generics(generics),
  );
  for method in [
    "labeled_len",
    "labeled_is_empty",
    "insert_labeled",
    "with_labeled",
    "labeled_extend",
    "labeled_retain",
    "clear_labeled",
    "take_labeled",
  ] {
    let compact = method_text(&text, method);
    assert!(
      !compact.contains("fn(&str)>:::vitrina::Mapping,"),
      "{method}"
    );
    assert!(!compact.contains("__private::TakeDefault,"), "{method}");
  }
}

#[test]
fn only_an_item_that_relaxes_sized_bounds_its_projections() {
  // The trait declares each key, value and member `Sized`, so an item with no `?Sized` parameter
  // writes no sizing witness. Two of them would be two candidates on Rust 1.87 wherever the key and
  // the value resolve to types that differ only in a lifetime, `(&'a (), T)` and `(&'b (), T)`, or
  // in their spelling of a higher-ranked type, `(fn(&str),)` twice.
  let pairs = map_field(
    named("pairs", "M"),
    MapShape::new().with_singular(ident("pair")),
    MapRow::ALL,
    true,
  );
  let callbacks = map_field(
    named("callbacks", "BTreeMap<(fn(&str),), (fn(&str),)>"),
    MapShape::new().with_singular(ident("callback")),
    MapRow::ALL,
    true,
  );
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<(&'a (), &'b (), T)>"),
    |families| families.with_skip_all(true),
  );
  let generics: Generics =
    parse_quote!(<'a, 'b, T, M: ::vitrina::Mapping<Key = (&'a (), T), Value = (&'b (), T)>>);
  let text = golden(
    "only_an_item_that_relaxes_sized_bounds_its_projections",
    &model(vec![pairs, callbacks, marker]).with_generics(generics),
  );
  assert!(!without_whitespace(&text).contains("Via<"));
}

#[test]
fn a_wrapper_or_an_alias_takes_the_users_bound() {
  // A wrapper or an alias over a parameter declared `?Sized`, in an element that must be `Sized`,
  // gets no bound from vitrina: whether it is `Sized` is in its definition. The user bounds the
  // parameter inside it once, `T: Sized`, which covers `W<'a, T>` and `W<'b, T>` alike; a bound
  // on each of them would be two bounds that differ only in a lifetime (E0282).
  let field_bound =
    |field: FieldModel| field.with_bounds(vec![parse_quote!(T: ::core::marker::Sized)]);
  let pairs = field_bound(members_field(
    named("pairs", "B"),
    SetShape::new()
      .with_singular(ident("pair"))
      .with_member(ty("(W<'a, T>, W<'b, T>, ())")),
    SetRow::ALL,
    true,
  ));
  let arrays = field_bound(map_field(
    named("arrays", "M"),
    MapShape::new()
      .with_singular(ident("array"))
      .with_key(ty("[A<'a, T>; 1]"))
      .with_value(ty("[A<'b, T>; 1]")),
    MapRow::ALL,
    true,
  ));
  let marker = with_families(
    named(
      "marker",
      "::core::marker::PhantomData<(&'a (), &'b (), *const T)>",
    ),
    |families| families.with_skip_all(true),
  );
  let text = golden(
    "a_wrapper_or_an_alias_takes_the_users_bound",
    &model(vec![pairs, arrays, marker]).with_generics(parse_quote!(<'a, 'b, T: ?Sized, B, M>)),
  );
  for method in [
    "insert_pair",
    "with_pair",
    "pairs_extend",
    "pairs_retain",
    "insert_array",
    "get_array",
    "arrays_retain",
  ] {
    let compact = method_text(&text, method);
    assert_eq!(
      compact.matches("T:::core::marker::Sized").count(),
      1,
      "{method}"
    );
  }
  let compact = without_whitespace(&text);
  for part in [
    "W<'a,T>:::core",
    "W<'b,T>:::core",
    "A<'a,T>:::core",
    "A<'b,T>:::core",
    "for<'__vitrina",
  ] {
    assert!(!compact.contains(part), "writes {part}");
  }
}

#[test]
fn an_associated_type_takes_the_users_bound() {
  // An associated type in an element that must be `Sized` gets no bound from vitrina, nor does a
  // wrapper around one: the user writes the associated type's bound at its own lifetimes, which an
  // impl for `Tr<'static>` alone, and a caller that knows only `P: Tr<'a>`, can both prove.
  let out_bound = |field: FieldModel| {
    field.with_bounds(vec![parse_quote!(
      <P as Tr<'a>>::Out: ::core::marker::Sized
    )])
  };
  let pairs = out_bound(members_field(
    named("pairs", "B"),
    SetShape::new()
      .with_singular(ident("pair"))
      .with_member(ty("(<P as Tr<'a>>::Out, u8)")),
    &[SetRow::Insert],
    false,
  ));
  let wrapped = out_bound(members_field(
    named("wrapped", "C"),
    SetShape::new().with_singular(ident("wrap")).with_member(ty(
      "(W<'a, <P as Tr<'a>>::Out>, W<'b, <P as Tr<'a>>::Out>, ())",
    )),
    &[SetRow::Insert],
    false,
  ));
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<(&'a (), &'b (), P)>"),
    |families| families.with_skip_all(true),
  );
  let text = golden(
    "an_associated_type_takes_the_users_bound",
    &model(vec![pairs, wrapped, marker]).with_generics(parse_quote!(<'a, 'b, P: Tr<'a>, B, C>)),
  );
  for method in ["insert_pair", "insert_wrap"] {
    let compact = method_text(&text, method);
    assert_eq!(
      compact
        .matches("<PasTr<'a>>::Out:::core::marker::Sized")
        .count(),
      1,
      "{method}"
    );
    assert!(!compact.contains("for<'__vitrina"), "{method}");
    for wrapper in [
      "W<'a,<PasTr<'a>>::Out>:::core",
      "W<'b,<PasTr<'a>>::Out>:::core",
    ] {
      assert!(!compact.contains(wrapper), "{method} bounds {wrapper}");
    }
  }
}

#[test]
fn only_a_relaxed_parameter_is_bound_sized() {
  // In a stated type's elements that must be `Sized`, vitrina bounds a type parameter declared
  // `?Sized`, and nothing else: not a parameter that is `Sized` already, nor a wrapper, a tuple
  // whose last element is an associated type, or the associated type. The user bounds those.
  let parts = members_field(
    named("parts", "B"),
    SetShape::new()
      .with_singular(ident("part"))
      .with_member(ty("([T; 1], [U; 1], (u8, P::Target), W<'a, T>, ())")),
    &[SetRow::Insert],
    false,
  )
  .with_bounds(vec![parse_quote!(
    <P as ::core::ops::Deref>::Target: ::core::marker::Sized
  )]);
  let marker = with_families(
    named(
      "marker",
      "::core::marker::PhantomData<(&'a (), *const T, U, P)>",
    ),
    |families| families.with_skip_all(true),
  );
  let text = golden(
    "only_a_relaxed_parameter_is_bound_sized",
    &model(vec![parts, marker])
      .with_generics(parse_quote!(<'a, T: ?Sized, U, P: ::core::ops::Deref, B>)),
  );
  let compact = method_text(&text, "insert_part");
  assert_eq!(compact.matches(",T:::core::marker::Sized,").count(), 1);
  assert_eq!(compact.matches("::Target:::core::marker::Sized").count(), 1);
  for part in [
    "U:::core",
    "W<'a,T>:::core",
    "(u8,P::Target):::core",
    "P::Target:::core",
    "for<'",
  ] {
    assert!(!compact.contains(part), "writes {part}");
  }
}

#[test]
fn the_users_bound_sizes_what_vitrina_does_not() {
  // R11's four shapes, each with the bound the docs give, in one item that declares `T: ?Sized`:
  // a wrapper over `T`, bounded `W<'a, T>: Sized`, which a forwarding caller can prove; two
  // aliases of one type over `P::Target`, bounded once through the associated type; an alias of
  // an associated type the trait declares `Sized`, which needs no bound; and a key that a bound
  // makes `(u8, P::Target)`, bounded through the associated type.
  let target_bound =
    || -> WherePredicate { parse_quote!(<P as ::core::ops::Deref>::Target: ::core::marker::Sized) };
  let wrapped = members_field(
    named("wrapped", "B"),
    SetShape::new()
      .with_singular(ident("wrap"))
      .with_member(ty("(W<'a, T>, u8)")),
    &[SetRow::Insert],
    false,
  )
  .with_bounds(vec![parse_quote!(W<'a, T>: ::core::marker::Sized)]);
  let aliased = members_field(
    named("aliased", "C"),
    SetShape::new()
      .with_singular(ident("alias"))
      .with_member(ty("(A<P::Target>, Al<P::Target>, ())")),
    &[SetRow::Insert],
    false,
  )
  .with_bounds(vec![target_bound()]);
  let outs = members_field(
    named("outs", "D"),
    SetShape::new()
      .with_singular(ident("out"))
      .with_member(ty("(Out<'a, Q>, u8)")),
    &[SetRow::Insert],
    false,
  );
  let keyed = map_field(
    named("keyed", "M"),
    MapShape::new().with_singular(ident("key")),
    &[MapRow::Insert],
    false,
  )
  .with_bounds(vec![target_bound()]);
  let marker = with_families(
    named(
      "marker",
      "::core::marker::PhantomData<(&'a (), *const T, P, Q)>",
    ),
    |families| families.with_skip_all(true),
  );
  let generics: Generics = parse_quote!(
    <
      'a,
      T: ?Sized,
      P: ::core::ops::Deref,
      Q: Tr<'a>,
      B,
      C,
      D,
      M: ::vitrina::Mapping<Key = (u8, P::Target)>,
    >
  );
  let text = golden(
    "the_users_bound_sizes_what_vitrina_does_not",
    &model(vec![wrapped, aliased, outs, keyed, marker]).with_generics(generics),
  );
  let compact = without_whitespace(&text);
  for part in [
    "A<P::Target>:::core",
    "Al<P::Target>:::core",
    "Out<'a,Q>:::core",
    "for<'",
  ] {
    assert!(!compact.contains(part), "writes {part}");
  }
  assert_eq!(
    method_text(&text, "insert_wrap")
      .matches("W<'a,T>:::core::marker::Sized")
      .count(),
    1
  );
}

#[test]
fn a_label_or_a_const_path_names_no_parameter() {
  // A loop label named like the item's lifetime is no use of it, and `N::SIZE` reads the type
  // `N`, not the const parameter: both fields are concrete, so their rows write no `Mapping`. On
  // callback storage beside a row bound on `Value<F>`, in an item with a `?Sized` parameter, such a
  // predicate gave E0282 on Rust 1.87 to 1.89.
  let field = |name: &str, storage: &str| {
    let mut field = only_map_rows(
      named(name, storage),
      MapShape::new().with_singular(ident(name)),
      &[MapRow::Insert, MapRow::Len],
    );
    let bound: WherePredicate = syn::parse_str(&format!(
      "::vitrina::Value<{storage}>: ::core::marker::Copy"
    ))
    .unwrap();
    field
      .families_mut()
      .map_mut()
      .row_mut(MapRow::Insert)
      .common_mut()
      .set_bounds(vec![bound]);
    field
  };
  let labeled = field(
    "labeled",
    "BTreeMap<[u8; { 'done: loop { break 'done !(usize::MAX) } }], fn(&str)>",
  );
  let sized = field("sized", "BTreeMap<[u8; N::SIZE], fn(&str)>");
  let marker = with_families(
    named(
      "marker",
      "::core::marker::PhantomData<(&'done (), *const T)>",
    ),
    |families| families.with_skip_all(true),
  );
  let text = golden(
    "a_label_or_a_const_path_names_no_parameter",
    &model(vec![labeled, sized, marker])
      .with_generics(parse_quote!(<'done, T: ?Sized, const N: usize>)),
  );
  for method in ["insert_labeled", "labeled_len", "insert_sized", "sized_len"] {
    let compact = method_text(&text, method);
    assert!(
      !compact.contains("fn(&str)>:::vitrina::Mapping"),
      "{method}"
    );
  }
}

#[test]
fn option_collections_tables() {
  // Optional sequence, map and set combining `vec`/`map`/`members` with `option_vec`/
  // `option_map`/`option_members` across every row, plus `clear`, `without` and `take`.
  let tags = with_families(
    named("tags", "Option<Vec<String>>")
      .with_shape(FieldShape::Vec(VecShape::new().with_singular(ident("tag"))))
      .with_option_collection(OptionCollection::Vec),
    |f| {
      let mut f = with_clears(f.with_skips(vec![Family::Get]), true);
      for key in VecKey::ALL {
        f.vec_mut().row_mut(key).set_enabled(true);
      }
      for &row in OptionVecRow::ALL {
        f.option_vec_mut().row_mut(row).set_enabled(true);
      }
      f
    },
  );
  let scores = with_families(
    named("scores", "Option<BTreeMap<String, u32>>")
      .with_shape(FieldShape::Map(
        MapShape::new().with_singular(ident("score")),
      ))
      .with_option_collection(OptionCollection::Map),
    |f| {
      let mut f = with_clears(f.with_skips(vec![Family::Get]), true);
      for &row in MapRow::ALL {
        f.map_mut().row_mut(row).set_enabled(true);
      }
      for &row in OptionMapRow::ALL {
        f.option_map_mut().row_mut(row).set_enabled(true);
      }
      f
    },
  );
  let flags = with_families(
    named("flags", "Option<BTreeSet<String>>")
      .with_shape(FieldShape::Members(
        SetShape::new().with_singular(ident("flag")),
      ))
      .with_option_collection(OptionCollection::Members),
    |f| {
      let mut f = with_clears(f.with_skips(vec![Family::Get]), true);
      for &row in SetRow::ALL {
        f.members_mut().row_mut(row).set_enabled(true);
      }
      for &row in OptionSetRow::ALL {
        f.option_members_mut().row_mut(row).set_enabled(true);
      }
      f
    },
  );

  let text = golden(
    "option_collections_tables",
    &model(vec![tags, scores, flags]),
  );
  let compact = without_whitespace(&text);
  for part in [
    "pubfntags_map<",
    "pubfntags_map_or<",
    "pubfntags_map_or_else<",
    "pubfntags_is_some_and<",
    "pubfntags_is_none_or<",
    "pubfntags_map_mut<",
    "pubfntags_map_each<",
    "pubfntags_map_into<",
    "pubfntags_or_empty(",
    "pubfntags_as_deref(",
    "pubfntags_as_deref_mut(",
    "pubfntags_or_insert_default(",
    "pubfntags_or_insert_with<",
    "pubfntags_is_none_or_empty(",
    "pubfntags_replace(",
    "pubfntags_set_none(",
    "pubfnscores_map_each<",
    "pubfnscores_map_into<",
    "pubfnscores_set_none(",
    "pubfnflags_map_into<",
    "pubfnflags_set_none(",
    "<Option<Vec<String>>as::vitrina::OptionalSequence>::or_empty(&self.tags)",
    "<Option<BTreeMap<String,u32>,>as::vitrina::OptionalMapping>::set_none(&mutself.scores)",
    "<Option<BTreeSet<String>>as::vitrina::OptionalSet>::set_none(&mutself.flags)",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
}

#[test]
fn option_collections_defaults_and_generic() {
  // Default policy (read rows on, mutators off) on a generic optional sequence, plus opt-in
  // mutators on lifetime- and type-parameterized optional map and set fields.
  let tags = with_families(
    named("tags", "Option<C>").with_option_collection(OptionCollection::Vec),
    |f| f.with_skips(vec![Family::Get]),
  );
  let scores = with_families(
    named("scores", "Option<BTreeMap<&'a str, V>>").with_option_collection(OptionCollection::Map),
    |f| {
      let mut f = f.with_skips(vec![Family::Get]);
      f.option_map_mut()
        .row_mut(OptionMapRow::OrInsertDefault)
        .set_enabled(true);
      f.option_map_mut()
        .row_mut(OptionMapRow::MapEach)
        .set_enabled(true);
      f.option_map_mut()
        .row_mut(OptionMapRow::SetNone)
        .set_enabled(true);
      f
    },
  );
  let flags = with_families(
    named("flags", "Option<BTreeSet<K>>").with_option_collection(OptionCollection::Members),
    |f| {
      let mut f = f.with_skips(vec![Family::Get]);
      f.option_members_mut()
        .row_mut(OptionSetRow::OrInsertDefault)
        .set_enabled(true);
      f.option_members_mut()
        .row_mut(OptionSetRow::SetNone)
        .set_enabled(true);
      f
    },
  );
  let text = golden(
    "option_collections_defaults_and_generic",
    &model(vec![tags, scores, flags]).with_generics(parse_quote!(<'a, K, V, C>)),
  );
  let compact = without_whitespace(&text);
  // Read rows are on by default on `tags`.
  for part in [
    "pubfntags_map<",
    "pubfntags_map_or<",
    "pubfntags_map_or_else<",
    "pubfntags_is_some_and<",
    "pubfntags_is_none_or<",
    "pubfntags_map_into<",
    "pubfntags_or_empty(",
    "pubfntags_as_deref(",
    "pubfntags_is_none_or_empty(",
    "::vitrina::__private::OptionalSequenceOps",
    "::vitrina::__private::OptionalMappingOps",
    "::vitrina::__private::OptionalSetOps",
    "::vitrina::__private::OptionalMappingIter<",
    "::vitrina::__private::OptionalSetIter<",
    "::vitrina::__private::OptionalMappingDefault<",
    "::vitrina::__private::OptionalSetDefault<",
  ] {
    assert!(compact.contains(part), "missing {part}");
  }
  // Mutating rows stay off by default on `tags`.
  for absent in [
    "pubfntags_map_mut<",
    "pubfntags_map_each<",
    "pubfntags_as_deref_mut(",
    "pubfntags_or_insert_default(",
    "pubfntags_or_insert_with<",
    "pubfntags_replace(",
    "pubfntags_set_none(",
  ] {
    assert!(!compact.contains(absent), "unexpected {absent}");
  }
}
