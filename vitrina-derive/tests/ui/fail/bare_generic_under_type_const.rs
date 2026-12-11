#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
#[vitrina(get(const))]
pub struct S<T> {
  value: T,
}

fn main() {}
