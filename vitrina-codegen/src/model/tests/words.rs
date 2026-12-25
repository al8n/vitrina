//! Tests for the shape words and the rows of the `vec`, `map` and `members` tables.

use crate::{
  Family, FieldShape, MapRow, MapShape, OptionMapRow, OptionSetRow, OptionShape, OptionVecRow,
  SetRow, SetShape, ShapeWord, VariantFamily, VecKey, VecShape,
};

#[test]
fn option_needs_changes_and_switches_on() {
  let word = ShapeWord::Option;
  assert_eq!(word.word(), "option");
  assert_eq!(word.needed_by(), [Family::MaybeSet, Family::MaybeWith]);
  assert_eq!(
    word.changes(),
    [Family::Set, Family::With, Family::Clear, Family::Without]
  );
  assert_eq!(word.switches_on(), [Family::Ref, Family::RefMut]);
}

#[test]
fn vec_needs_changes_and_switches_on() {
  let word = ShapeWord::Vec;
  assert_eq!(word.word(), "vec");

  let rows: Vec<Family> = VecKey::ALL.into_iter().map(Family::Vec).collect();
  assert_eq!(
    word.needed_by(),
    rows,
    "every row of the table, and not `take`"
  );
  assert!(!word.needed_by().contains(&Family::Take));

  assert_eq!(word.changes(), [Family::Clear, Family::Without]);

  let on: Vec<Family> = [
    VecKey::Push,
    VecKey::With,
    VecKey::Extend,
    VecKey::Insert,
    VecKey::Remove,
    VecKey::Pop,
    VecKey::Retain,
    VecKey::Truncate,
  ]
  .into_iter()
  .map(Family::Vec)
  .chain([Family::Take])
  .collect();
  assert_eq!(word.switches_on(), on);
}

#[test]
fn map_needs_changes_and_switches_on() {
  let word = ShapeWord::Map;
  assert_eq!(word.word(), "map");

  let rows: Vec<Family> = MapRow::ALL.iter().copied().map(Family::Map).collect();
  assert_eq!(
    word.needed_by(),
    rows,
    "every row of the table, and not `take`"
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
fn members_needs_changes_and_switches_on() {
  let word = ShapeWord::Members;
  assert_eq!(word.word(), "members");

  let rows: Vec<Family> = SetRow::ALL.iter().copied().map(Family::Members).collect();
  assert_eq!(
    word.needed_by(),
    rows,
    "every row of the table, and not `take`"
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
  .map(Family::Members)
  .chain([Family::Take])
  .collect();
  assert_eq!(word.switches_on(), on);
}

#[test]
fn option_collection_words_need_change_and_switch_on() {
  let vec_rows: Vec<Family> = OptionVecRow::ALL
    .iter()
    .copied()
    .map(Family::OptionVec)
    .collect();
  assert_eq!(ShapeWord::OptionVec.word(), "option_vec");
  assert_eq!(ShapeWord::OptionVec.needed_by(), vec_rows);
  assert_eq!(ShapeWord::OptionVec.changes(), []);
  let vec_on: Vec<Family> = OptionVecRow::ALL
    .iter()
    .copied()
    .filter(|row| row.on_by_default())
    .map(Family::OptionVec)
    .collect();
  assert_eq!(ShapeWord::OptionVec.switches_on(), vec_on);
  assert_eq!(vec_on.len(), 9);

  let map_rows: Vec<Family> = OptionMapRow::ALL
    .iter()
    .copied()
    .map(Family::OptionMap)
    .collect();
  assert_eq!(ShapeWord::OptionMap.word(), "option_map");
  assert_eq!(ShapeWord::OptionMap.needed_by(), map_rows);
  assert_eq!(ShapeWord::OptionMap.changes(), []);
  let map_on: Vec<Family> = OptionMapRow::ALL
    .iter()
    .copied()
    .filter(|row| row.on_by_default())
    .map(Family::OptionMap)
    .collect();
  assert_eq!(ShapeWord::OptionMap.switches_on(), map_on);
  assert_eq!(map_on.len(), 8);

  let set_rows: Vec<Family> = OptionSetRow::ALL
    .iter()
    .copied()
    .map(Family::OptionMembers)
    .collect();
  assert_eq!(ShapeWord::OptionMembers.word(), "option_members");
  assert_eq!(ShapeWord::OptionMembers.needed_by(), set_rows);
  assert_eq!(ShapeWord::OptionMembers.changes(), []);
  let set_on: Vec<Family> = OptionSetRow::ALL
    .iter()
    .copied()
    .filter(|row| row.on_by_default())
    .map(Family::OptionMembers)
    .collect();
  assert_eq!(ShapeWord::OptionMembers.switches_on(), set_on);
  assert_eq!(set_on.len(), 8);
}

#[test]
fn every_family_names_the_word_it_needs() {
  for &word in ShapeWord::WORDS {
    for family in word.needed_by() {
      assert_eq!(family.needs(), Some(word), "{family:?}");
    }
  }
  let rows = VecKey::ALL
    .into_iter()
    .map(Family::Vec)
    .chain(MapRow::ALL.iter().copied().map(Family::Map))
    .chain(SetRow::ALL.iter().copied().map(Family::Members))
    .chain(OptionVecRow::ALL.iter().copied().map(Family::OptionVec))
    .chain(OptionMapRow::ALL.iter().copied().map(Family::OptionMap))
    .chain(OptionSetRow::ALL.iter().copied().map(Family::OptionMembers));
  for family in Family::ALL_WORDS.iter().copied().chain(rows) {
    let needed = ShapeWord::WORDS
      .iter()
      .any(|word| word.needed_by().contains(&family));
    assert_eq!(family.needs().is_some(), needed, "{family:?}");
  }
}

#[test]
fn the_shape_words() {
  let words: Vec<&str> = ShapeWord::WORDS.iter().map(|word| word.word()).collect();
  assert_eq!(
    words,
    [
      "option",
      "vec",
      "map",
      "members",
      "option_vec",
      "option_map",
      "option_members",
    ]
  );
  // `ALL` keeps 0.1.0's type and value: an array of the two words that 0.1.0 had.
  #[allow(deprecated)]
  let [first, second] = ShapeWord::ALL;
  assert_eq!((first, second), (ShapeWord::Option, ShapeWord::Vec));
}

#[test]
fn a_shape_has_its_word() {
  assert_eq!(FieldShape::Plain.word(), None);
  assert_eq!(
    FieldShape::Option(OptionShape::new()).word(),
    Some(ShapeWord::Option)
  );
  assert_eq!(
    FieldShape::Vec(VecShape::new()).word(),
    Some(ShapeWord::Vec)
  );
  assert_eq!(
    FieldShape::Map(MapShape::new()).word(),
    Some(ShapeWord::Map)
  );
  assert_eq!(
    FieldShape::Members(SetShape::new()).word(),
    Some(ShapeWord::Members)
  );
}

#[test]
fn the_vec_keys_with_take_are_the_designs_sixteen() {
  let keys: Vec<&str> = VecKey::ALL
    .into_iter()
    .map(VecKey::key)
    .chain([Family::Take.word()])
    .collect();
  assert_eq!(
    keys,
    [
      "len", "is_empty", "at", "at_mut", "contains", "iter", "iter_mut", "push", "with", "extend",
      "insert", "remove", "pop", "retain", "truncate", "take",
    ]
  );
  for (index, key) in VecKey::ALL.into_iter().enumerate() {
    assert_eq!(key.index(), index);
    assert_eq!(Family::Vec(key).word(), key.key());
  }
}

#[test]
fn the_vec_defaults() {
  let on: Vec<VecKey> = VecKey::ALL
    .into_iter()
    .filter(|key| key.on_by_default())
    .collect();
  assert_eq!(
    on,
    [
      VecKey::Push,
      VecKey::With,
      VecKey::Extend,
      VecKey::Insert,
      VecKey::Remove,
      VecKey::Pop,
      VecKey::Retain,
      VecKey::Truncate,
    ]
  );
  let needs_singular: Vec<VecKey> = VecKey::ALL
    .into_iter()
    .filter(|key| key.needs_singular())
    .collect();
  assert_eq!(needs_singular, [VecKey::With]);
  let mut_self: Vec<VecKey> = VecKey::ALL
    .into_iter()
    .filter(|key| key.returns_mut_self())
    .collect();
  assert_eq!(
    mut_self,
    [
      VecKey::Push,
      VecKey::Extend,
      VecKey::Insert,
      VecKey::Retain,
      VecKey::Truncate
    ]
  );
}

#[test]
fn the_vec_method_names() {
  let names = |singular: Option<&str>| -> Vec<Option<String>> {
    VecKey::ALL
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
      "set",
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
  // `WORDS` keeps 0.1.0's type and value: an array of the sixteen non-table families of 0.1.0.
  #[allow(deprecated)]
  let legacy: [Family; 16] = Family::WORDS;
  assert_eq!(legacy.len(), 16);
  assert!(!legacy.contains(&Family::Replace));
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
    assert_eq!(Family::Members(row).word(), row.key());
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
fn the_option_collection_rows_indices_defaults_and_names() {
  for (index, &row) in OptionVecRow::ALL.iter().enumerate() {
    assert_eq!(row.index(), index);
    assert_eq!(Family::OptionVec(row).word(), row.key());
    assert_eq!(row.method_name("tags"), format!("tags_{}", row.key()));
  }
  for (index, &row) in OptionMapRow::ALL.iter().enumerate() {
    assert_eq!(row.index(), index);
    assert_eq!(Family::OptionMap(row).word(), row.key());
    assert_eq!(row.method_name("scores"), format!("scores_{}", row.key()));
  }
  for (index, &row) in OptionSetRow::ALL.iter().enumerate() {
    assert_eq!(row.index(), index);
    assert_eq!(Family::OptionMembers(row).word(), row.key());
    assert_eq!(row.method_name("flags"), format!("flags_{}", row.key()));
  }
  let vec_mut_self: Vec<OptionVecRow> = OptionVecRow::ALL
    .iter()
    .copied()
    .filter(|row| row.returns_mut_self())
    .collect();
  assert_eq!(vec_mut_self, [OptionVecRow::MapEach, OptionVecRow::SetNone]);
  let map_mut_self: Vec<OptionMapRow> = OptionMapRow::ALL
    .iter()
    .copied()
    .filter(|row| row.returns_mut_self())
    .collect();
  assert_eq!(map_mut_self, [OptionMapRow::MapEach, OptionMapRow::SetNone]);
  let set_mut_self: Vec<OptionSetRow> = OptionSetRow::ALL
    .iter()
    .copied()
    .filter(|row| row.returns_mut_self())
    .collect();
  assert_eq!(set_mut_self, [OptionSetRow::SetNone]);
}
