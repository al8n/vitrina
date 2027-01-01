#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(setter)]
pub struct Account {
  #[view(skip(set))]
  balance: u64,
}

fn main() {}
