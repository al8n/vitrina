//! `members` and `map` fields on concrete storage whose member or value a bound of the field, or of
//! one row, equates with a `?Sized` parameter of the item, in any spelling of the storage's type:
//! each row that names it, where that equality is in scope, bounds the parameter `Sized`, so each
//! struct is a type for an unsized parameter and every row exists for a sized one.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::{
  collections::{BTreeMap, BTreeSet},
  marker::PhantomData,
};

use vitrina::View;

// One row's own bound: `insert` alone has the equality, and the other rows name the storage's own
// member.
#[derive(View)]
#[view(skip(get))]
pub struct Tags<T: ?Sized> {
  #[view(members(
    item = tag,
    contains,
    insert(bound = "BTreeSet<u8>: ::vitrina::Set<Member = T>")
  ))]
  tags: BTreeSet<u8>,
  marker: PhantomData<Box<T>>,
}

// The field's own bound, in every row of the field.
#[derive(View)]
#[view(skip(get))]
pub struct Pairs<V: ?Sized> {
  #[view(
    bound = "BTreeMap<String, u8>: ::vitrina::Mapping<Value = V>",
    map(item = pair, get, get_mut)
  )]
  pairs: BTreeMap<String, u8>,
  marker: PhantomData<Box<V>>,
}

// The where-clause and a row's bound, each spelling the storage's type another way.
#[derive(View)]
#[view(skip(get))]
pub struct Bytes<T: ?Sized, U: ?Sized>
where
  BTreeSet::<u8,>: ::vitrina::Set<Member = T>,
{
  #[view(members(item = byte, contains))]
  bytes: BTreeSet<u8>,
  #[view(members(item = bit, insert(bound = "BTreeSet<(bool)>: ::vitrina::Set<Member = U>")))]
  bits: BTreeSet<bool>,
  marker: PhantomData<(Box<T>, Box<U>)>,
}

fn main() {
  let tags: Tags<u8> = Tags {
    tags: BTreeSet::new(),
    marker: PhantomData,
  };
  let mut tags = tags.with_tag(1);
  assert!(tags.insert_tag(2));
  assert!(tags.contains_tag(&2));
  tags.tags_extend([3]).tags_retain(|tag| *tag != 3);
  assert!(tags.remove_tag(&1));
  assert_eq!(tags.take_tags().len(), 1);

  let pairs: Pairs<u8> = Pairs {
    pairs: BTreeMap::new(),
    marker: PhantomData,
  };
  let mut pairs = pairs.with_pair(String::from("a"), 1);
  assert_eq!(pairs.insert_pair(String::from("b"), 2), None);
  assert_eq!(pairs.get_pair("a"), Some(&1));
  *pairs.get_pair_mut("b").unwrap() += 1;
  pairs
    .pairs_extend([(String::from("c"), 3)])
    .pairs_retain(|key, _| key != "c");
  assert_eq!(pairs.remove_pair("b"), Some(3));
  assert_eq!(pairs.take_pairs().len(), 1);

  let bytes: Bytes<u8, bool> = Bytes {
    bytes: BTreeSet::new(),
    bits: BTreeSet::new(),
    marker: PhantomData,
  };
  let mut bytes = bytes.with_byte(1).with_bit(true);
  assert!(bytes.insert_byte(2));
  assert!(bytes.insert_bit(false));
  assert!(bytes.contains_byte(&2));
  bytes.bytes_extend([3]).bytes_retain(|byte| *byte != 3);
  bytes.bits_extend([true]).bits_retain(|bit| *bit);
  assert!(bytes.remove_byte(&1));
  assert!(bytes.remove_bit(&true));
}
