#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(get(const))]
pub struct S<T> {
  value: T,
}

fn main() {}
