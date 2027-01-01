#![deny(deprecated)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[deprecated]
fn legacy(value: u8) -> u8 {
  value
}

#[derive(View)]
#[view(skip(get), view = none)]
struct Item {
  #[deprecated]
  #[view(setter(type = u8, fn = legacy))]
  value: u8,
}

fn main() {}
