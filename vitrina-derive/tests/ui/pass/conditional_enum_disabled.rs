#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(from_str(trim, attrs(cfg(any()))))]
enum Trimmed {
  #[view(alias = " bad")]
  A,
}

#[derive(View)]
#[view(from_str(ignore_case, attrs(cfg(any()))))]
enum Colliding {
  #[view(alias = "user_post")]
  A,
  #[view(alias = "USER-POST")]
  B,
}

fn main() {}
