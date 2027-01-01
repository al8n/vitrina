#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(replace, seq(replace = false))]
pub struct Data {
  #[view(seq)]
  values: Vec<u8>,
}

fn main() {}
