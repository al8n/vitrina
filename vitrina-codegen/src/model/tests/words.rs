//! The shape words and the `vec` table, against the design's tables.

use crate::{Family, FieldShape, OptionShape, ShapeWord, VariantFamily, VecKey, VecShape};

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

  assert_eq!(word.changes(), [Family::Clear]);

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
fn every_family_names_the_word_it_needs() {
  for word in ShapeWord::ALL {
    for family in word.needed_by() {
      assert_eq!(family.needs(), Some(word), "{family:?}");
    }
  }
  for family in Family::WORDS {
    let needed = ShapeWord::ALL
      .iter()
      .any(|word| word.needed_by().contains(&family));
    assert_eq!(family.needs().is_some(), needed, "{family:?}");
  }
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
  let words: Vec<&str> = Family::WORDS.into_iter().map(Family::word).collect();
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
