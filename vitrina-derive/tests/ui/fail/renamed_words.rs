#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::collections::{BTreeMap, BTreeSet};

use vitrina::View;

#[derive(View)]
struct OldVec {
  #[view(vec)]
  items: Vec<u8>,
}

#[derive(View)]
struct OldMembers {
  #[view(members)]
  tags: BTreeSet<u8>,
}

#[derive(View)]
struct OldOption {
  #[view(option)]
  value: Option<u8>,
}

#[derive(View)]
struct OldOptionVec {
  #[view(option_vec)]
  items: Option<Vec<u8>>,
}

#[derive(View)]
struct OldOptionMap {
  #[view(option_map)]
  scores: Option<BTreeMap<u8, u8>>,
}

#[derive(View)]
struct OldOptionMembers {
  #[view(option_members)]
  tags: Option<BTreeSet<u8>>,
}

fn main() {}
