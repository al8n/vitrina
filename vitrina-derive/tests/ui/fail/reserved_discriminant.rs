#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

const __VITRINA_TAG: isize = 7;

#[derive(View)]
#[view(view = none)]
enum Code {
  A = crate::__VITRINA_TAG,
}

fn main() {}
