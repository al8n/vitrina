#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
pub struct S {
  #[vitrina(default(value = "abc"oops))]
  name: &'static str,
}

fn main() {}
