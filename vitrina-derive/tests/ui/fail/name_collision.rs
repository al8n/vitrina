#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
pub struct S {
  #[vitrina(ref)]
  x: u8,
  x_ref: u8,
}

fn main() {}
