#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
pub struct S {
  #[view(ref)]
  x: u8,
  x_ref: u8,
}

fn main() {}
