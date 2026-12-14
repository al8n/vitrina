#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(skip(get), new(attrs(cfg(any()))), default)]
struct MissingDefault {
  #[view(new(init(value = 7)))]
  value: u8,
}

fn main() {}
