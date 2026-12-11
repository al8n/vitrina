//! A `const` getter reads a field in a `const` item.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
#[vitrina(get(const))]
pub struct Limits {
  max: u32,
  name: &'static str,
}

const LIMITS: Limits = Limits {
  max: 8,
  name: "default",
};
const MAX: u32 = LIMITS.max();
const NAME: &str = LIMITS.name();

fn main() {
  assert_eq!(MAX, 8);
  assert_eq!(NAME, "default");
}
