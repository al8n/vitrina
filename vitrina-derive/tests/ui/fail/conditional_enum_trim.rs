#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(from_str(trim, attrs(cfg(all()))))]
enum Choice {
  #[view(alias = " bad")]
  A,
}

fn main() {}
