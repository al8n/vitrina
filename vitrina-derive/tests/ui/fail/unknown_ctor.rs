#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
#[vitrina(new)]
pub struct S {
  #[vitrina(new(ctor = build, arg))]
  value: u8,
}

fn main() {}
