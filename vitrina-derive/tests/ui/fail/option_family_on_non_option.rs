#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
pub struct S {
  #[vitrina(maybe_set)]
  value: u8,
}

fn main() {}
