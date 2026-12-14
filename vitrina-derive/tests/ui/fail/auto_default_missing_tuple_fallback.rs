#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(skip(get), new(attrs(cfg(any()))), default)]
struct MissingDefaultForTupleWithMoreThanOneField(
  #[view(default)] u8,
  #[view(new(init(value = 7)))] u16,
);

fn main() {}
