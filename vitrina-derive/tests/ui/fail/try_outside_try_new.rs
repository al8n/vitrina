#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use core::num::ParseIntError;

use vitrina::View;

fn parse(s: &str) -> Result<u8, ParseIntError> {
  s.parse()
}

#[derive(View)]
#[view(new)]
pub struct S {
  #[view(new(type = &str, fn = parse, try))]
  value: u8,
}

fn main() {}
