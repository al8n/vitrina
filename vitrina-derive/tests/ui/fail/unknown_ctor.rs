#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(new)]
pub struct S {
  #[view(new(ctor = build, arg))]
  value: u8,
}

fn main() {}
