#![deny(overflowing_literals)]
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(skip(get), view = none, default(fields))]
struct Config<T> {
  #[view(default(value = None, fn(bound = T: Copy, attrs(allow(overflowing_literals)))))]
  value: Option<T>,
  #[view(default(value = 300))]
  other: u8,
}

fn main() {}
