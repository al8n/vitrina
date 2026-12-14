#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
pub struct S {
  #[view(maybe_set)]
  value: u8,
}

fn main() {}
