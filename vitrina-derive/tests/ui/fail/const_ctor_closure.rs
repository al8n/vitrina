#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(view = none, new(const))]
struct DirectConstCtor {
  #[view(new(fn = |x: u8| x + 1))]
  value: u8,
}

const fn const_zero<T: Copy>(_: T) -> u8 {
  0
}

#[derive(View)]
#[view(view = none, new(const))]
struct InlineConstCtor {
  #[view(new(type = impl Copy, fn = const_zero))]
  first: u8,
  #[view(new(fn = |x: u8| x + 1))]
  second: u8,
}

#[derive(View)]
#[view(view = none)]
struct ConstGetterAndSetter {
  #[view(
    get(const, type = u8, fn = |x: &u8| *x + 1),
    setter(const, fn = |x: u8| x + 1),
  )]
  value: u8,
}

fn main() {}
