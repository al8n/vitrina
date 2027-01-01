#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
pub struct S {
  #[view(setter(const, into))]
  name: String,
}

fn main() {}
