//! A `members` field with `item` and one without, each calling every row of its table.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::collections::{BTreeSet, HashSet};

use vitrina::View;

#[derive(View, Default)]
#[view(skip(get))]
pub struct Labels {
  #[view(members(item = tag, len, is_empty, contains), clear, without)]
  tags: BTreeSet<String>,
  #[view(members(len, is_empty, contains))]
  ids: HashSet<u64>,
}

fn main() {
  let mut labels = Labels::default().with_tag(String::from("rust"));
  assert!(labels.insert_tag(String::from("go")));
  assert!(!labels.insert_tag(String::from("go")));
  assert_eq!(labels.tags_len(), 2);
  assert!(!labels.tags_is_empty());
  // A lookup takes any form the member borrows as.
  assert!(labels.contains_tag("rust"));
  assert!(labels.contains_tag(&String::from("go")));
  labels
    .tags_extend([String::from("zig")])
    .tags_retain(|tag| tag != "zig");
  assert!(labels.remove_tag("go"));
  assert!(!labels.remove_tag("go"));
  assert_eq!(labels.take_tags().len(), 1);
  labels.insert_tag(String::from("c"));
  labels.clear_tags();
  assert!(labels.tags_is_empty());
  let mut labels = labels.with_tag(String::from("d")).without_tags();
  assert!(labels.tags_is_empty());

  // Without `item`, every row is `<field>_<key>`, and there is no append builder.
  assert!(labels.ids_insert(7));
  labels.ids_extend([8, 9]).ids_retain(|id| *id != 9);
  assert_eq!((labels.ids_len(), labels.ids_is_empty()), (2, false));
  assert!(labels.ids_contains(&7));
  assert!(labels.ids_remove(&8));
  assert_eq!(labels.take_ids().len(), 1);
}
