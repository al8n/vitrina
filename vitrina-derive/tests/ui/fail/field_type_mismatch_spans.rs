#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
pub struct WrongTypes {
  #[view(set)]
  name: String,
  #[view(set)]
  port: u16,
  #[view(set)]
  title: String,
  #[view(map)]
  count: u32,
  #[view(optional, skip(ref), setter)]
  label: u16,
  #[view(toggle)]
  toggle_field: u8,
  #[view(set_if)]
  set_if_field: u8,
  #[view(with_if)]
  with_if_field: u8,
}

fn main() {}
