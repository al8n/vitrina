//! End-to-end compile-pass coverage for 0.2 `set`, `skip(map)`, shape-scoped `skip(seq(take))`,
//! and edition 2024 keyword normalization on explicit renames.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::collections::{BTreeMap, BTreeSet};

use vitrina::View;

#[derive(View)]
pub struct Tags {
  #[view(set)]
  tags: BTreeSet<u8>,
}

#[derive(View)]
#[view(skip(map))]
pub struct Index {
  #[view(map)]
  entries: BTreeMap<u8, u8>,
}

#[derive(View)]
#[view(skip(map))]
pub struct IndexWithOptional {
  #[view(map)]
  entries: BTreeMap<u8, u8>,
  #[view(optional(seq))]
  items: Option<Vec<u8>>,
}

#[derive(View)]
#[view(skip(seq(take)))]
pub struct ScopedTakeData {
  #[view(seq)]
  values: Vec<u8>,
  #[view(map)]
  counts: BTreeMap<u8, u8>,
}

#[derive(View)]
struct KeywordRenameData {
  #[view(setter(rename = gen))]
  value: u8,
}

fn main() {
  let mut t = Tags {
    tags: BTreeSet::new(),
  };
  assert!(t.tags_insert(3));
  assert_eq!(t.take_tags(), BTreeSet::from([3]));

  let idx = Index {
    entries: BTreeMap::from([(1, 10)]),
  };
  assert_eq!(idx.entries().get(&1), Some(&10));

  let opt = IndexWithOptional {
    entries: BTreeMap::new(),
    items: Some(vec![1, 2, 3]),
  };
  assert_eq!(opt.items_map(|xs| xs.len()), Some(3));

  let mut data = ScopedTakeData {
    values: vec![1, 2],
    counts: BTreeMap::from([(7, 9)]),
  };
  data.values_push(3);
  assert_eq!(data.values(), &[1, 2, 3]);
  assert_eq!(data.take_counts(), BTreeMap::from([(7, 9)]));

  let mut kw = KeywordRenameData { value: 0 };
  kw.gen_(42);
  assert_eq!(kw.value(), 42);
}
