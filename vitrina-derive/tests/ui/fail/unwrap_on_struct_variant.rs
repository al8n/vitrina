#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
pub enum E {
  #[vitrina(unwrap)]
  Point { x: u8 },
}

fn main() {}
