#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

pub struct Opaque;

#[derive(View)]
pub struct S {
  value: Opaque,
}

fn main() {}
