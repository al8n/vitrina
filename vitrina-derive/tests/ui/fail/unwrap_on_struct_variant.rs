#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
pub enum E {
  #[view(unwrap)]
  Point { x: u8 },
}

fn main() {}
