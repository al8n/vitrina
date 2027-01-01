#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(skip(new), new)]
pub struct S {
  x: u8,
}

fn main() {}
