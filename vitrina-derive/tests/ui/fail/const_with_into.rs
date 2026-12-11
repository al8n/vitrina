#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
pub struct S {
  #[vitrina(set(const, into))]
  name: String,
}

fn main() {}
