#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(skip(push))]
pub struct Plain {
  x: u8,
}

fn main() {}
