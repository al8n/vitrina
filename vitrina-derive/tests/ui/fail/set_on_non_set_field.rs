#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
pub struct Plain {
  #[view(set)]
  x: u32,
}

fn main() {}
