//! `members`, `map` and `vec` fields whose member, key, value or item is a `?Sized` parameter of the
//! item, through its bounds: each row that moves one, or slices the items, is bounded `Sized`, so
//! the struct is a type for an unsized parameter and every row exists for a sized one.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::{
  collections::{BTreeSet, HashMap},
  marker::PhantomData,
};

use vitrina::{Mapping, Sequence, Set, View};

#[derive(View)]
#[view(skip(get))]
pub struct Bag<
  T: ?Sized,
  K: ?Sized,
  V: ?Sized,
  B: Set<Member = T>,
  M: Mapping<Key = K, Value = V>,
  Q: Sequence<Item = T>,
> {
  #[view(members(item = tag, len, is_empty, contains), clear, without)]
  tags: B,
  #[view(map(item = entry, len, is_empty, get, get_mut, contains_key), clear, without)]
  index: M,
  #[view(vec(item = item, len, is_empty, at, at_mut, contains, iter, iter_mut))]
  items: Q,
  marker: PhantomData<(Box<T>, Box<K>, Box<V>)>,
}

type Strings = Bag<String, String, u32, BTreeSet<String>, HashMap<String, u32>, Vec<String>>;

fn main() {
  let bag: Strings = Bag {
    tags: BTreeSet::new(),
    index: HashMap::new(),
    items: Vec::new(),
    marker: PhantomData,
  };
  let mut bag = bag
    .with_tag(String::from("a"))
    .with_entry(String::from("a"), 1)
    .with_item(String::from("a"));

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

  // `vec`: the rows that move an item or slice the items.
  bag
    .push_item(String::from("b"))
    .insert_item(0, String::from("c"))
    .items_extend([String::from("d")]);
  assert_eq!((bag.items_len(), bag.items_is_empty()), (4, false));
  assert_eq!(bag.item_at(0).map(String::as_str), Some("c"));
  bag.item_at_mut(0).unwrap().push('!');
  assert!(bag.contains_item(&String::from("c!")));
  assert_eq!(bag.items_iter().count(), 4);
  for item in bag.items_iter_mut() {
    item.push('.');
  }
  assert_eq!(bag.remove_item(0), "c!.");
  assert_eq!(bag.pop_item().as_deref(), Some("d."));
  bag.items_retain(|item| item != "a.").items_truncate(1);

  assert_eq!(bag.take_tags().len(), 1);
  assert_eq!(bag.take_index().len(), 1);
  assert_eq!(bag.take_items(), [String::from("b.")]);
  bag.clear_tags().clear_index();
  let bag = bag.without_tags().without_index();
  assert!(bag.tags.is_empty() && bag.index.is_empty());
}
