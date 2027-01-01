//! Tests for the shape words and the rows of the `seq`, `map` and `set` tables.

use crate::{
  Family, FieldShape, MapRow, MapShape, OptionalMapRow, OptionalSeqRow, OptionalSetRow,
  OptionalShape, SeqKey, SeqShape, SetRow, SetShape, ShapeWord, VariantFamily,
};

#[test]
fn optional_needs_changes_and_switches_on() {
  let word = ShapeWord::Optional;
  assert_eq!(word.word(), "optional");
  assert_eq!(
    word.needed_by(),
    [
      Family::MaybeSet,
      Family::MaybeWith,
      Family::OptionalRef,
      Family::OptionalRefMut,
      Family::OptionalTake,
      Family::OptionalReplace,
    ]
  );
  assert_eq!(
    word.changes(),
    [Family::Setter, Family::With, Family::Clear, Family::Without]
  );
  assert_eq!(word.switches_on(), [Family::Ref]);
}

#[test]
fn optional_switches_on_matches_merged_defaults() {
  use proc_macro2::Span;
  use syn::{Ident, parse_quote};

  use crate::{FieldIdent, FieldModel, StructModel, StructShape};

  let mut field = FieldModel::new(
    FieldIdent::Named(Ident::new("timeout", Span::call_site())),
    parse_quote!(Option<u64>),
  );
  field.set_shape(FieldShape::Optional(OptionalShape::new()));
  let model = StructModel::new(Ident::new("S", Span::call_site()), StructShape::Named)
    .with_fields(vec![field]);
  let merged = model.merge_field(0).unwrap();
  let switched_on = ShapeWord::Optional.switches_on();

  assert_eq!(switched_on, [Family::Ref]);
  assert_eq!(
    !merged.families().refs().is_empty(),
    switched_on.contains(&Family::Ref)
  );
  assert_eq!(
    !merged.families().ref_muts().is_empty(),
    switched_on.contains(&Family::RefMut)
  );
}

#[test]
fn seq_needs_changes_and_switches_on() {
  let word = ShapeWord::Seq;
  assert_eq!(word.word(), "seq");

  let rows: Vec<Family> = SeqKey::ALL
    .into_iter()
    .map(Family::Seq)
    .chain([Family::SeqTake, Family::SeqReplace])
    .collect();
  assert_eq!(
    word.needed_by(),
    rows,
    "every row of the table and shape-scoped take/replace, not bare `take`"
  );
  assert!(!word.needed_by().contains(&Family::Take));
  assert!(!word.needed_by().contains(&Family::Replace));

  assert_eq!(word.changes(), [Family::Clear, Family::Without]);

  let on: Vec<Family> = [
    SeqKey::Push,
    SeqKey::With,
    SeqKey::Extend,
    SeqKey::Insert,
    SeqKey::Remove,
    SeqKey::Pop,
    SeqKey::Retain,
    SeqKey::Truncate,
  ]
  .into_iter()
  .map(Family::Seq)
  .chain([Family::Take])
  .collect();
  assert_eq!(word.switches_on(), on);
}

#[test]
fn map_needs_changes_and_switches_on() {
  let word = ShapeWord::Map;
  assert_eq!(word.word(), "map");

  let rows: Vec<Family> = MapRow::ALL
    .iter()
    .copied()
    .map(Family::Map)
    .chain([Family::MapTake, Family::MapReplace])
    .collect();
  assert_eq!(
    word.needed_by(),
    rows,
    "every row of the table and shape-scoped take/replace, not bare `take`"
  );
  assert_eq!(word.changes(), [Family::Clear, Family::Without]);
  let on: Vec<Family> = [
    MapRow::Insert,
    MapRow::With,
    MapRow::Extend,
    MapRow::Remove,
    MapRow::Retain,
  ]
  .into_iter()
  .map(Family::Map)
  .chain([Family::Take])
  .collect();
  assert_eq!(word.switches_on(), on);
}

#[test]
fn set_needs_changes_and_switches_on() {
  let word = ShapeWord::Set;
  assert_eq!(word.word(), "set");

  let rows: Vec<Family> = SetRow::ALL
    .iter()
    .copied()
    .map(Family::Set)
    .chain([Family::SetTake, Family::SetReplace])
    .collect();
  assert_eq!(
    word.needed_by(),
    rows,
    "every row of the table and shape-scoped take/replace, not bare `take`"
  );
  assert_eq!(word.changes(), [Family::Clear, Family::Without]);
  let on: Vec<Family> = [
    SetRow::Insert,
    SetRow::With,
    SetRow::Extend,
    SetRow::Remove,
    SetRow::Retain,
  ]
  .into_iter()
  .map(Family::Set)
  .chain([Family::Take])
  .collect();
  assert_eq!(word.switches_on(), on);
}

#[test]
fn optional_collection_words_need_change_and_switch_on() {
  let seq_rows: Vec<Family> = OptionalSeqRow::ALL
    .iter()
    .copied()
    .map(Family::OptionalSeq)
    .collect();
  assert_eq!(ShapeWord::OptionalSeq.word(), "optional(seq)");
  assert_eq!(ShapeWord::OptionalSeq.needed_by(), seq_rows);
  assert_eq!(ShapeWord::OptionalSeq.changes(), []);
  let seq_on: Vec<Family> = OptionalSeqRow::ALL
    .iter()
    .copied()
    .filter(|row| row.on_by_default())
    .map(Family::OptionalSeq)
    .collect();
  assert_eq!(ShapeWord::OptionalSeq.switches_on(), seq_on);
  assert_eq!(seq_on.len(), 9);

  let map_rows: Vec<Family> = OptionalMapRow::ALL
    .iter()
    .copied()
    .map(Family::OptionalMap)
    .collect();
  assert_eq!(ShapeWord::OptionalMap.word(), "optional(map)");
  assert_eq!(ShapeWord::OptionalMap.needed_by(), map_rows);
  assert_eq!(ShapeWord::OptionalMap.changes(), []);
  let map_on: Vec<Family> = OptionalMapRow::ALL
    .iter()
    .copied()
    .filter(|row| row.on_by_default())
    .map(Family::OptionalMap)
    .collect();
  assert_eq!(ShapeWord::OptionalMap.switches_on(), map_on);
  assert_eq!(map_on.len(), 8);

  let set_rows: Vec<Family> = OptionalSetRow::ALL
    .iter()
    .copied()
    .map(Family::OptionalSet)
    .collect();
  assert_eq!(ShapeWord::OptionalSet.word(), "optional(set)");
  assert_eq!(ShapeWord::OptionalSet.needed_by(), set_rows);
  assert_eq!(ShapeWord::OptionalSet.changes(), []);
  let set_on: Vec<Family> = OptionalSetRow::ALL
    .iter()
    .copied()
    .filter(|row| row.on_by_default())
    .map(Family::OptionalSet)
    .collect();
  assert_eq!(ShapeWord::OptionalSet.switches_on(), set_on);
  assert_eq!(set_on.len(), 8);
}

#[test]
fn every_family_names_the_word_it_needs() {
  for &word in ShapeWord::WORDS {
    for family in word.needed_by() {
      assert_eq!(family.needs(), Some(word), "{family:?}");
    }
  }
  let rows = [
    Family::OptionalRef,
    Family::OptionalRefMut,
    Family::OptionalTake,
    Family::OptionalReplace,
  ]
  .into_iter()
  .chain(SeqKey::ALL.into_iter().map(Family::Seq))
  .chain([Family::SeqTake, Family::SeqReplace])
  .chain(MapRow::ALL.iter().copied().map(Family::Map))
  .chain([Family::MapTake, Family::MapReplace])
  .chain(SetRow::ALL.iter().copied().map(Family::Set))
  .chain([Family::SetTake, Family::SetReplace])
  .chain(OptionalSeqRow::ALL.iter().copied().map(Family::OptionalSeq))
  .chain(OptionalMapRow::ALL.iter().copied().map(Family::OptionalMap))
  .chain(OptionalSetRow::ALL.iter().copied().map(Family::OptionalSet));
  for family in Family::ALL_WORDS.iter().copied().chain(rows) {
    for &word in ShapeWord::WORDS {
      assert_eq!(
        family.needs() == Some(word),
        word.needed_by().contains(&family),
        "{family:?} vs {word:?}"
      );
    }
  }
}

#[test]
fn the_shape_words() {
  let words: Vec<&str> = ShapeWord::WORDS.iter().map(|word| word.word()).collect();
  assert_eq!(
    words,
    [
      "optional",
      "seq",
      "map",
      "set",
      "optional(seq)",
      "optional(map)",
      "optional(set)",
    ]
  );
}

#[test]
fn a_shape_has_its_word() {
  assert_eq!(FieldShape::Plain.word(), None);
  assert_eq!(
    FieldShape::Optional(OptionalShape::new()).word(),
    Some(ShapeWord::Optional)
  );
  assert_eq!(
    FieldShape::Seq(SeqShape::new()).word(),
    Some(ShapeWord::Seq)
  );
  assert_eq!(
    FieldShape::Map(MapShape::new()).word(),
    Some(ShapeWord::Map)
  );
  assert_eq!(
    FieldShape::Set(SetShape::new()).word(),
    Some(ShapeWord::Set)
  );
}

#[test]
fn the_seq_keys_with_take_are_the_designs_sixteen() {
  let keys: Vec<&str> = SeqKey::ALL
    .into_iter()
    .map(SeqKey::key)
    .chain([Family::Take.word()])
    .collect();
  assert_eq!(
    keys,
    [
      "len", "is_empty", "at", "at_mut", "contains", "iter", "iter_mut", "push", "with", "extend",
      "insert", "remove", "pop", "retain", "truncate", "take",
    ]
  );
  for (index, key) in SeqKey::ALL.into_iter().enumerate() {
    assert_eq!(key.index(), index);
    assert_eq!(Family::Seq(key).word(), key.key());
  }
}

#[test]
fn the_seq_defaults() {
  let on: Vec<SeqKey> = SeqKey::ALL
    .into_iter()
    .filter(|key| key.on_by_default())
    .collect();
  assert_eq!(
    on,
    [
      SeqKey::Push,
      SeqKey::With,
      SeqKey::Extend,
      SeqKey::Insert,
      SeqKey::Remove,
      SeqKey::Pop,
      SeqKey::Retain,
      SeqKey::Truncate,
    ]
  );
  let needs_singular: Vec<SeqKey> = SeqKey::ALL
    .into_iter()
    .filter(|key| key.needs_singular())
    .collect();
  assert_eq!(needs_singular, [SeqKey::With]);
  let mut_self: Vec<SeqKey> = SeqKey::ALL
    .into_iter()
    .filter(|key| key.returns_mut_self())
    .collect();
  assert_eq!(
    mut_self,
    [
      SeqKey::Push,
      SeqKey::Extend,
      SeqKey::Insert,
      SeqKey::Retain,
      SeqKey::Truncate
    ]
  );
}

#[test]
fn the_seq_method_names() {
  let names = |singular: Option<&str>| -> Vec<Option<String>> {
    SeqKey::ALL
      .into_iter()
      .map(|key| key.method_name("items", singular))
      .collect()
  };
  let some = |name: &str| Some(name.to_owned());

  assert_eq!(
    names(None),
    [
      some("items_len"),
      some("items_is_empty"),
      some("items_at"),
      some("items_at_mut"),
      some("items_contains"),
      some("items_iter"),
      some("items_iter_mut"),
      some("items_push"),
      None,
      some("items_extend"),
      some("items_insert"),
      some("items_remove"),
      some("items_pop"),
      some("items_retain"),
      some("items_truncate"),
    ]
  );
  assert_eq!(
    names(Some("tag")),
    [
      some("items_len"),
      some("items_is_empty"),
      some("tag_at"),
      some("tag_at_mut"),
      some("contains_tag"),
      some("items_iter"),
      some("items_iter_mut"),
      some("push_tag"),
      some("with_tag"),
      some("items_extend"),
      some("insert_tag"),
      some("remove_tag"),
      some("pop_tag"),
      some("items_retain"),
      some("items_truncate"),
    ]
  );
}

#[test]
fn the_family_words() {
  let words: Vec<&str> = Family::ALL_WORDS
    .iter()
    .copied()
    .map(Family::word)
    .collect();
  assert_eq!(
    words,
    [
      "get",
      "mut",
      "ref",
      "ref_mut",
      "into",
      "setter",
      "with",
      "clear",
      "update",
      "maybe_set",
      "maybe_with",
      "without",
      "take",
      "replace",
      "toggle",
      "set_if",
      "with_if",
    ]
  );
  let words: Vec<&str> = VariantFamily::ALL
    .into_iter()
    .map(VariantFamily::word)
    .collect();
  assert_eq!(words, ["is", "unwrap", "try_unwrap"]);
}

#[test]
fn the_map_keys_with_take_are_the_designs_eleven() {
  let keys: Vec<&str> = MapRow::ALL
    .iter()
    .map(|row| row.key())
    .chain([Family::Take.word()])
    .collect();
  assert_eq!(
    keys,
    [
      "len",
      "is_empty",
      "get",
      "get_mut",
      "contains_key",
      "insert",
      "with",
      "extend",
      "remove",
      "retain",
      "take",
    ]
  );
  for (index, &row) in MapRow::ALL.iter().enumerate() {
    assert_eq!(row.index(), index);
    assert_eq!(Family::Map(row).word(), row.key());
  }
}

#[test]
fn the_members_keys_with_take_are_the_designs_nine() {
  let keys: Vec<&str> = SetRow::ALL
    .iter()
    .map(|row| row.key())
    .chain([Family::Take.word()])
    .collect();
  assert_eq!(
    keys,
    [
      "len", "is_empty", "contains", "insert", "with", "extend", "remove", "retain", "take",
    ]
  );
  for (index, &row) in SetRow::ALL.iter().enumerate() {
    assert_eq!(row.index(), index);
    assert_eq!(Family::Set(row).word(), row.key());
  }
}

#[test]
fn the_map_and_members_defaults() {
  let on: Vec<MapRow> = MapRow::ALL
    .iter()
    .copied()
    .filter(|row| row.on_by_default())
    .collect();
  assert_eq!(
    on,
    [
      MapRow::Insert,
      MapRow::With,
      MapRow::Extend,
      MapRow::Remove,
      MapRow::Retain
    ]
  );
  let on: Vec<SetRow> = SetRow::ALL
    .iter()
    .copied()
    .filter(|row| row.on_by_default())
    .collect();
  assert_eq!(
    on,
    [
      SetRow::Insert,
      SetRow::With,
      SetRow::Extend,
      SetRow::Remove,
      SetRow::Retain
    ]
  );

  let needs_singular: Vec<MapRow> = MapRow::ALL
    .iter()
    .copied()
    .filter(|row| row.needs_singular())
    .collect();
  assert_eq!(needs_singular, [MapRow::With]);
  let needs_singular: Vec<SetRow> = SetRow::ALL
    .iter()
    .copied()
    .filter(|row| row.needs_singular())
    .collect();
  assert_eq!(needs_singular, [SetRow::With]);

  let mut_self: Vec<MapRow> = MapRow::ALL
    .iter()
    .copied()
    .filter(|row| row.returns_mut_self())
    .collect();
  assert_eq!(mut_self, [MapRow::Extend, MapRow::Retain]);
  let mut_self: Vec<SetRow> = SetRow::ALL
    .iter()
    .copied()
    .filter(|row| row.returns_mut_self())
    .collect();
  assert_eq!(mut_self, [SetRow::Extend, SetRow::Retain]);
}

#[test]
fn the_map_method_names() {
  let names = |singular: Option<&str>| -> Vec<Option<String>> {
    MapRow::ALL
      .iter()
      .map(|row| row.method_name("scores", singular))
      .collect()
  };
  let some = |name: &str| Some(name.to_owned());

  assert_eq!(
    names(None),
    [
      some("scores_len"),
      some("scores_is_empty"),
      some("scores_get"),
      some("scores_get_mut"),
      some("scores_contains_key"),
      some("scores_insert"),
      None,
      some("scores_extend"),
      some("scores_remove"),
      some("scores_retain"),
    ]
  );
  assert_eq!(
    names(Some("score")),
    [
      some("scores_len"),
      some("scores_is_empty"),
      some("get_score"),
      some("get_score_mut"),
      some("contains_score"),
      some("insert_score"),
      some("with_score"),
      some("scores_extend"),
      some("remove_score"),
      some("scores_retain"),
    ]
  );
}

#[test]
fn the_members_method_names() {
  let names = |singular: Option<&str>| -> Vec<Option<String>> {
    SetRow::ALL
      .iter()
      .map(|row| row.method_name("tags", singular))
      .collect()
  };
  let some = |name: &str| Some(name.to_owned());

  assert_eq!(
    names(None),
    [
      some("tags_len"),
      some("tags_is_empty"),
      some("tags_contains"),
      some("tags_insert"),
      None,
      some("tags_extend"),
      some("tags_remove"),
      some("tags_retain"),
    ]
  );
  assert_eq!(
    names(Some("tag")),
    [
      some("tags_len"),
      some("tags_is_empty"),
      some("contains_tag"),
      some("insert_tag"),
      some("with_tag"),
      some("tags_extend"),
      some("remove_tag"),
      some("tags_retain"),
    ]
  );
}

#[test]
fn the_optional_collection_rows_indices_defaults_and_names() {
  for (index, &row) in OptionalSeqRow::ALL.iter().enumerate() {
    assert_eq!(row.index(), index);
    assert_eq!(Family::OptionalSeq(row).word(), row.key());
    assert_eq!(row.method_name("tags"), format!("tags_{}", row.key()));
  }
  for (index, &row) in OptionalMapRow::ALL.iter().enumerate() {
    assert_eq!(row.index(), index);
    assert_eq!(Family::OptionalMap(row).word(), row.key());
    assert_eq!(row.method_name("scores"), format!("scores_{}", row.key()));
  }
  for (index, &row) in OptionalSetRow::ALL.iter().enumerate() {
    assert_eq!(row.index(), index);
    assert_eq!(Family::OptionalSet(row).word(), row.key());
    assert_eq!(row.method_name("flags"), format!("flags_{}", row.key()));
  }
  let seq_mut_self: Vec<OptionalSeqRow> = OptionalSeqRow::ALL
    .iter()
    .copied()
    .filter(|row| row.returns_mut_self())
    .collect();
  assert_eq!(
    seq_mut_self,
    [OptionalSeqRow::MapEach, OptionalSeqRow::SetNone]
  );
  let map_mut_self: Vec<OptionalMapRow> = OptionalMapRow::ALL
    .iter()
    .copied()
    .filter(|row| row.returns_mut_self())
    .collect();
  assert_eq!(
    map_mut_self,
    [OptionalMapRow::MapEach, OptionalMapRow::SetNone]
  );
  let set_mut_self: Vec<OptionalSetRow> = OptionalSetRow::ALL
    .iter()
    .copied()
    .filter(|row| row.returns_mut_self())
    .collect();
  assert_eq!(set_mut_self, [OptionalSetRow::SetNone]);
}
