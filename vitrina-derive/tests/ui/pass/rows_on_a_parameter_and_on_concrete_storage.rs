//! A `map` field whose type is a parameter of the item, answered by the item's own bound, and `map`
//! and `members` fields of concrete types on an item with a parameter, which their impls answer.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use vitrina::{Mapping, View};

#[derive(View)]
#[view(skip(get))]
pub struct Index<M: Mapping> {
  #[view(map(item = entry, len, get, contains_key))]
  m: M,
}

#[derive(View)]
#[view(skip(get))]
pub struct Holder<T> {
  #[view(map(item = entry, len, get))]
  data: HashMap<String, usize>,
  #[view(members(item = tag, contains))]
  tags: BTreeSet<usize>,
  other: T,
}

// Each struct is a type for any argument its bounds admit.
fn any_holder(_: &Holder<String>) {}

fn main() {
  let mut index = Index {
    m: BTreeMap::<String, u32>::new(),
  }
  .with_entry(String::from("a"), 1);
  assert_eq!(index.insert_entry(String::from("b"), 2), None);
  assert_eq!(index.m_len(), 2);
  assert_eq!(index.get_entry("a"), Some(&1));
  assert!(index.contains_entry("b"));
  index
    .m_extend([(String::from("c"), 3)])
    .m_retain(|_, value| *value > 1);
  assert_eq!(index.remove_entry("b"), Some(2));
  assert_eq!(index.take_m().len(), 1);

  let mut holder = Holder {
    data: HashMap::new(),
    tags: BTreeSet::new(),
    other: 0_u8,
  }
  .with_entry(String::from("a"), 1)
  .with_tag(1);
  assert_eq!(holder.insert_entry(String::from("b"), 2), None);
  assert!(holder.insert_tag(2));
  assert_eq!(holder.data_len(), 2);
  assert_eq!(holder.get_entry("b"), Some(&2));
  assert!(holder.contains_tag(&2));
  holder
    .data_extend([(String::from("c"), 3)])
    .data_retain(|key, _| key != "a");
  holder.tags_extend([3]).tags_retain(|tag| *tag != 1);
  assert_eq!(holder.remove_entry("b"), Some(2));
  assert!(holder.remove_tag(&2));
  assert_eq!(holder.take_data().len(), 1);
  assert_eq!(holder.take_tags().len(), 1);
  any_holder(&Holder {
    data: HashMap::new(),
    tags: BTreeSet::new(),
    other: String::new(),
  });
}
