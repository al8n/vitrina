//! `members` and `map` fields whose member, key or value is a `?Sized` parameter of the item, an
//! equality in the item's bounds or where-clause giving it: each row that names one bounds it
//! `Sized`, so each struct is a type for an unsized parameter and every row exists for a sized one.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::{
  collections::{BTreeMap, BTreeSet, HashMap},
  marker::PhantomData,
};

use vitrina::{Mapping, Set, View};

// The bound of the parameter the field's type is.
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

// A where-clause on a type that names only a lifetime of the item.
#[derive(View)]
#[view(skip(get))]
pub struct Words<'a, T: ?Sized>
where
  BTreeSet<&'a str>: Set<Member = T>,
{
  #[view(members(item = word, contains))]
  words: BTreeSet<&'a str>,
  marker: PhantomData<Box<T>>,
}

// A where-clause on a concrete type, written through the runtime's path, which the rows read.
#[derive(View)]
#[view(skip(get))]
pub struct Bytes<T: ?Sized, V: ?Sized>
where
  BTreeSet<u8>: ::vitrina::Set<Member = T>,
  BTreeMap<u8, u8>: ::vitrina::Mapping<Value = V>,
{
  #[view(members(item = byte, contains))]
  bytes: BTreeSet<u8>,
  #[view(map(item = pair, get))]
  pairs: BTreeMap<u8, u8>,
  marker: PhantomData<(Box<T>, Box<V>)>,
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

  assert!(bag.insert_tag(String::from("b")));
  assert_eq!((bag.tags_len(), bag.tags_is_empty()), (2, false));
  assert!(bag.contains_tag("b"));
  bag
    .tags_extend([String::from("c")])
    .tags_retain(|tag| tag != "c");
  assert!(bag.remove_tag("b"));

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

  let mut words: Words<'static, &'static str> = Words {
    words: BTreeSet::new(),
    marker: PhantomData,
  };
  assert!(words.insert_word("a"));
  words.words_extend(["b"]).words_retain(|word| *word != "b");
  assert!(words.contains_word("a"));
  assert!(words.remove_word("a"));

  let bytes: Bytes<u8, u8> = Bytes {
    bytes: BTreeSet::new(),
    pairs: BTreeMap::new(),
    marker: PhantomData,
  };
  let mut bytes = bytes.with_byte(1).with_pair(1, 2);
  assert!(bytes.insert_byte(2));
  assert!(bytes.contains_byte(&2));
  assert_eq!(bytes.get_pair(&1), Some(&2));
  bytes
    .pairs_extend([(3, 4)])
    .pairs_retain(|key, _| *key != 3);
  assert_eq!(bytes.remove_pair(&1), Some(2));
  assert!(bytes.remove_byte(&1));
}
