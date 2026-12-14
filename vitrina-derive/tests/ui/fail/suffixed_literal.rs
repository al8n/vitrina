#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
pub struct S {
  #[view(default(value = "abc"oops))]
  name: &'static str,
}

fn main() {}
