#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(skip(set))]
pub struct Account {
  balance: u64,
}

fn main() {}
