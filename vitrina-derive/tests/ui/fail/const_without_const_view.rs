#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

pub struct Opaque;

#[derive(Vitrina)]
pub struct S {
  #[vitrina(get(const))]
  value: Opaque,
}

fn main() {}
