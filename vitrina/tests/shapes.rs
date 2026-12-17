//! The rows of the `map` and `members` tables, written by hand as the emitters write them.
//!
//! On a concrete field a row carries no clause, except a lookup's on its own parameter, and a
//! lookup takes any form the key borrows as. On a field whose type names a parameter of the item,
//! a lifetime included, every row carries a clause on the field type, which binds each type the
//! row states, and the item is a type for any key.
#![cfg(feature = "std")]

use std::collections::{BTreeSet, HashMap};

/// A concrete `map` field, `scores` with the singular `score`.
pub struct Doc {
  scores: HashMap<String, u32>,
}

impl Doc {
  pub fn insert_score(&mut self, key: String, value: u32) -> Option<u32> {
    <HashMap<String, u32> as ::vitrina::Mapping>::insert(&mut self.scores, key, value)
  }

  pub fn get_score<__VitrinaI: ?Sized>(&self, key: &__VitrinaI) -> Option<&u32>
  where
    HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
  {
    <HashMap<String, u32> as ::vitrina::MapLookup<__VitrinaI>>::get(&self.scores, key)
  }

  // The same row with the value left to the trait, as the derive writes it.
  pub fn scores_get<__VitrinaI: ?Sized>(
    &self,
    key: &__VitrinaI,
  ) -> Option<&::vitrina::Value<HashMap<String, u32>>>
  where
    HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
  {
    <HashMap<String, u32> as ::vitrina::MapLookup<__VitrinaI>>::get(&self.scores, key)
  }

  pub fn get_score_mut<__VitrinaI: ?Sized>(&mut self, key: &__VitrinaI) -> Option<&mut u32>
  where
    HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
  {
    <HashMap<String, u32> as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.scores, key)
  }

  pub fn contains_score<__VitrinaI: ?Sized>(&self, key: &__VitrinaI) -> bool
  where
    HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
  {
    <HashMap<String, u32> as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.scores, key)
  }

  pub fn remove_score<__VitrinaI: ?Sized>(&mut self, key: &__VitrinaI) -> Option<u32>
  where
    HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
  {
    <HashMap<String, u32> as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.scores, key)
  }
}

#[test]
fn a_concrete_lookup_takes_a_str_and_a_string() {
  let mut doc = Doc {
    scores: HashMap::new(),
  };
  assert_eq!(doc.insert_score(String::from("alice"), 1), None);
  let owned = String::from("alice");
  // `__VitrinaI` is `str` here, and `String` below.
  assert_eq!(doc.get_score("alice"), Some(&1));
  assert_eq!(doc.get_score(&owned), Some(&1));
  assert_eq!(doc.scores_get("alice"), Some(&1));
  if let Some(score) = doc.get_score_mut("alice") {
    *score += 1;
  }
  assert!(doc.contains_score("alice"));
  assert!(!doc.contains_score("bob"));
  assert_eq!(doc.remove_score(&owned), Some(2));
  assert_eq!(doc.get_score("alice"), None);
}

/// A key with no `Hash`, `Eq` or `Ord`: no map or set of it can hold an entry.
pub struct NoHash;

/// Fields whose types name the item's parameters: `m`, with the singular `entry`, and `s`, with
/// the singular `member`.
pub struct Index<K, V> {
  m: HashMap<K, V>,
  s: BTreeSet<K>,
}

impl<K, V> Index<K, V> {
  pub fn m_len(&self) -> usize
  where
    HashMap<K, V>: ::vitrina::Mapping,
  {
    <HashMap<K, V> as ::vitrina::Mapping>::len(&self.m)
  }

  pub fn m_is_empty(&self) -> bool
  where
    HashMap<K, V>: ::vitrina::Mapping,
  {
    <HashMap<K, V> as ::vitrina::Mapping>::is_empty(&self.m)
  }

  pub fn get_entry<__VitrinaI: ?Sized>(&self, key: &__VitrinaI) -> Option<&V>
  where
    HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI, Value = V>,
  {
    <HashMap<K, V> as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, key)
  }

  pub fn get_entry_mut<__VitrinaI: ?Sized>(&mut self, key: &__VitrinaI) -> Option<&mut V>
  where
    HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI, Value = V>,
  {
    <HashMap<K, V> as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.m, key)
  }

  pub fn contains_entry<__VitrinaI: ?Sized>(&self, key: &__VitrinaI) -> bool
  where
    HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI>,
  {
    <HashMap<K, V> as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.m, key)
  }

  pub fn insert_entry(&mut self, key: K, value: V) -> Option<V>
  where
    HashMap<K, V>: ::vitrina::Mapping<Key = K, Value = V>,
  {
    <HashMap<K, V> as ::vitrina::Mapping>::insert(&mut self.m, key, value)
  }

  #[must_use]
  pub fn with_entry(mut self, key: K, value: V) -> Self
  where
    HashMap<K, V>: ::vitrina::Mapping<Key = K, Value = V>,
  {
    <HashMap<K, V> as ::vitrina::Mapping>::insert(&mut self.m, key, value);
    self
  }

  pub fn m_extend(&mut self, iter: impl IntoIterator<Item = (K, V)>) -> &mut Self
  where
    HashMap<K, V>: ::vitrina::Mapping<Key = K, Value = V>,
  {
    <HashMap<K, V> as ::vitrina::Mapping>::extend_from(&mut self.m, iter);
    self
  }

  pub fn remove_entry<__VitrinaI: ?Sized>(&mut self, key: &__VitrinaI) -> Option<V>
  where
    HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI, Value = V>,
  {
    <HashMap<K, V> as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, key)
  }

  pub fn m_retain(&mut self, f: impl FnMut(&K, &mut V) -> bool) -> &mut Self
  where
    HashMap<K, V>: ::vitrina::Mapping<Key = K, Value = V>,
  {
    <HashMap<K, V> as ::vitrina::Mapping>::retain(&mut self.m, f);
    self
  }

  pub fn clear_m(&mut self) -> &mut Self
  where
    HashMap<K, V>: ::vitrina::Mapping,
  {
    <HashMap<K, V> as ::vitrina::Mapping>::clear(&mut self.m);
    self
  }

  #[must_use]
  pub fn without_m(mut self) -> Self
  where
    HashMap<K, V>: ::vitrina::Mapping,
  {
    <HashMap<K, V> as ::vitrina::Mapping>::clear(&mut self.m);
    self
  }

  pub fn take_m(&mut self) -> HashMap<K, V>
  where
    HashMap<K, V>: ::core::default::Default,
  {
    ::core::mem::take(&mut self.m)
  }

  pub fn s_len(&self) -> usize
  where
    BTreeSet<K>: ::vitrina::Set,
  {
    <BTreeSet<K> as ::vitrina::Set>::len(&self.s)
  }

  pub fn s_is_empty(&self) -> bool
  where
    BTreeSet<K>: ::vitrina::Set,
  {
    <BTreeSet<K> as ::vitrina::Set>::is_empty(&self.s)
  }

  pub fn contains_member<__VitrinaI: ?Sized>(&self, member: &__VitrinaI) -> bool
  where
    BTreeSet<K>: ::vitrina::SetLookup<__VitrinaI>,
  {
    <BTreeSet<K> as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.s, member)
  }

  pub fn insert_member(&mut self, member: K) -> bool
  where
    BTreeSet<K>: ::vitrina::Set<Member = K>,
  {
    <BTreeSet<K> as ::vitrina::Set>::insert(&mut self.s, member)
  }

  #[must_use]
  pub fn with_member(mut self, member: K) -> Self
  where
    BTreeSet<K>: ::vitrina::Set<Member = K>,
  {
    <BTreeSet<K> as ::vitrina::Set>::insert(&mut self.s, member);
    self
  }

  pub fn s_extend(&mut self, iter: impl IntoIterator<Item = K>) -> &mut Self
  where
    BTreeSet<K>: ::vitrina::Set<Member = K>,
  {
    <BTreeSet<K> as ::vitrina::Set>::extend_from(&mut self.s, iter);
    self
  }

  pub fn remove_member<__VitrinaI: ?Sized>(&mut self, member: &__VitrinaI) -> bool
  where
    BTreeSet<K>: ::vitrina::SetLookup<__VitrinaI>,
  {
    <BTreeSet<K> as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.s, member)
  }

  pub fn s_retain(&mut self, f: impl FnMut(&K) -> bool) -> &mut Self
  where
    BTreeSet<K>: ::vitrina::Set<Member = K>,
  {
    <BTreeSet<K> as ::vitrina::Set>::retain(&mut self.s, f);
    self
  }

  pub fn clear_s(&mut self) -> &mut Self
  where
    BTreeSet<K>: ::vitrina::Set,
  {
    <BTreeSet<K> as ::vitrina::Set>::clear(&mut self.s);
    self
  }

  #[must_use]
  pub fn without_s(mut self) -> Self
  where
    BTreeSet<K>: ::vitrina::Set,
  {
    <BTreeSet<K> as ::vitrina::Set>::clear(&mut self.s);
    self
  }

  pub fn take_s(&mut self) -> BTreeSet<K>
  where
    BTreeSet<K>: ::core::default::Default,
  {
    ::core::mem::take(&mut self.s)
  }
}

/// `Index` is a type for a key with none of its maps' bounds: the rows exist where they hold.
fn any_key(_: &Index<NoHash, u32>) {}

#[test]
fn the_item_is_a_type_for_any_key() {
  let index: Index<NoHash, u32> = Index {
    m: HashMap::new(),
    s: BTreeSet::new(),
  };
  let _key = NoHash;
  any_key(&index);
}

#[test]
fn every_row_of_a_field_that_names_a_parameter() {
  let index: Index<String, u32> = Index {
    m: HashMap::new(),
    s: BTreeSet::new(),
  };
  let mut index = index
    .with_entry(String::from("a"), 1)
    .with_member(String::from("a"));
  assert_eq!(index.insert_entry(String::from("b"), 2), None);
  assert_eq!(index.insert_entry(String::from("b"), 3), Some(2));
  assert!(index.insert_member(String::from("b")));
  assert_eq!((index.m_len(), index.s_len()), (2, 2));
  assert!(!index.m_is_empty());
  assert!(!index.s_is_empty());

  let owned = String::from("a");
  assert_eq!(index.get_entry("a"), Some(&1));
  assert_eq!(index.get_entry(&owned), Some(&1));
  if let Some(value) = index.get_entry_mut("a") {
    *value += 10;
  }
  assert!(index.contains_entry("a") && !index.contains_entry("z"));
  assert!(index.contains_member("a") && !index.contains_member("z"));

  index
    .m_extend([(String::from("c"), 4)])
    .m_retain(|key, value| {
      *value += 1;
      key != "b"
    });
  index
    .s_extend([String::from("c")])
    .s_retain(|member| member != "b");
  assert_eq!(index.remove_entry("a"), Some(12));
  assert_eq!(index.remove_entry("a"), None);
  assert!(index.remove_member("a"));
  assert!(!index.remove_member("a"));
  assert_eq!(index.get_entry("c"), Some(&5));

  let taken = index.take_m();
  assert_eq!(taken.len(), 1);
  assert_eq!(index.take_s().len(), 1);
  index.insert_entry(String::from("d"), 6);
  index.insert_member(String::from("d"));
  index.clear_m().clear_s();
  assert!(index.m_is_empty() && index.s_is_empty());
  let index = index
    .with_entry(String::from("e"), 7)
    .with_member(String::from("e"))
    .without_m()
    .without_s();
  assert!(index.m_is_empty() && index.s_is_empty());
}

/// A field that names only a lifetime of the item: its clause binds its stated types too.
pub struct Words<'a> {
  m: HashMap<&'a str, u32>,
}

impl<'a> Words<'a> {
  pub fn m_insert(&mut self, key: &'a str, value: u32) -> Option<u32>
  where
    HashMap<&'a str, u32>: ::vitrina::Mapping<Key = &'a str, Value = u32>,
  {
    <HashMap<&'a str, u32> as ::vitrina::Mapping>::insert(&mut self.m, key, value)
  }

  pub fn m_get<__VitrinaI: ?Sized>(&self, key: &__VitrinaI) -> Option<&u32>
  where
    HashMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI, Value = u32>,
  {
    <HashMap<&'a str, u32> as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, key)
  }
}

#[test]
fn a_field_that_names_only_a_lifetime() {
  let text = String::from("word");
  let mut words = Words { m: HashMap::new() };
  assert_eq!(words.m_insert(&text, 1), None);
  assert_eq!(words.m_insert(&text, 2), Some(1));
  assert_eq!(words.m_get("word"), Some(&2));
}
