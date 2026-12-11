#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use core::num::ParseIntError;

use vitrina::Vitrina;

fn parse(s: &str) -> Result<u8, ParseIntError> {
  s.parse()
}

#[derive(Vitrina)]
#[vitrina(new)]
pub struct S {
  #[vitrina(new(type = &str, fn = parse, try))]
  value: u8,
}

fn main() {}
