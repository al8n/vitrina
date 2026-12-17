//! `members` and `map` fields whose member, key or value is a `?Sized` parameter of the item,
//! through its bounds: each row that moves one is bounded `Sized`, so the struct is a type for an
//! unsized parameter and every row exists for a sized one.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::{
  collections::{BTreeSet, HashMap},
  marker::PhantomData,
};

use vitrina::{Mapping, Set, View};

#[derive(View)]
#[view(skip(get))]
pub struct Bag<T: ?Sized, K: ?Sized, V: ?Sized, B: Set<Member = T>, M: Mapping<Key = K, Value = V>>
{
  #[view(members(item = tag, len, is_empty, contains), clear, without)]
  tags: B,
  #[view(map(item = entry, len, is_empty, get, get_mut, contains_key), clear, without)]
  index: M,
  marker: PhantomData<(Box<T>, Box<K>, Box<V>)>,
}

type Strings = Bag<String, String, u32, BTreeSet<String>, HashMap<String, u32>>;

fn main() {
  let bag: Strings = Bag {
    tags: BTreeSet::new(),
    index: HashMap::new(),
    marker: PhantomData,
  };
  let mut bag = bag
    .with_tag(String::from("a"))
    .with_entry(String::from("a"), 1);

  // `members`: `insert` and `with` move a member.
  assert!(bag.insert_tag(String::from("b")));
  assert_eq!((bag.tags_len(), bag.tags_is_empty()), (2, false));
  assert!(bag.contains_tag("b"));
  bag
    .tags_extend([String::from("c")])
    .tags_retain(|tag| tag != "c");
  assert!(bag.remove_tag("b"));

  // `map`: `insert` and `with` move a key and a value, `extend` a key, `remove` a value.
  assert_eq!(bag.insert_entry(String::from("b"), 2), None);
  assert_eq!((bag.index_len(), bag.index_is_empty()), (2, false));
  assert_eq!(bag.get_entry("a"), Some(&1));
  *bag.get_entry_mut("b").unwrap() += 1;
  assert!(bag.contains_entry("b"));
  bag
    .index_extend([(String::from("c"), 4)])
    .index_retain(|key, _| key != "c");
  assert_eq!(bag.remove_entry("b"), Some(3));

  assert_eq!(bag.take_tags().len(), 1);
  assert_eq!(bag.take_index().len(), 1);
  bag.clear_tags().clear_index();
  let bag = bag.without_tags().without_index();
  assert!(bag.tags.is_empty() && bag.index.is_empty());
}
