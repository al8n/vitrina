#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(new)]
struct RemovedInitPath {
  #[view(new(init(path = make_id)))]
  id: u32,
}

#[derive(View)]
struct RemovedDefaultPath {
  #[view(default(path = make_id))]
  id: u32,
}

#[derive(View)]
struct QuotedNonPathDefault {
  #[view(default = "hello world")]
  greeting: String,
}

fn main() {}
