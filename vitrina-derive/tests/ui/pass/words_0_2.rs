//! Bare `vis = ...` on types, fields, and variants (with entry `vis` winning), plus manual `new`
//! alongside named constructors on structs and unit structs.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

mod inner {
  use super::View;

  #[derive(View)]
  #[view(vis = pub(crate), new, setter)]
  pub struct Config {
    a: u8,
    #[view(vis = pub(super), get(vis = pub))]
    b: u8,
    #[view(vis = pub(self))]
    c: u8,
  }

  impl Config {
    pub fn read_c(&self) -> u8 {
      self.c()
    }
  }

  #[derive(View)]
  #[view(new(name = create))]
  pub struct ManualNew {
    value: u32,
  }

  impl ManualNew {
    pub const fn new(value: u32) -> Self {
      Self { value }
    }
  }

  #[derive(View)]
  #[view(vis = pub(crate))]
  pub struct Unit;

  impl Unit {
    pub const fn new() -> Self {
      Self
    }
  }

  #[derive(View)]
  #[view(vis = pub(crate), as_str, from_str)]
  pub enum Role {
    Admin,
    #[view(vis = pub(super), is(vis = pub))]
    Guest,
  }
}

fn main() {
  let mut cfg = inner::Config::new(1, 2, 3);
  assert_eq!((cfg.a(), cfg.b(), cfg.read_c()), (1, 2, 3));
  cfg.set_a(10).set_b(20);
  assert_eq!((cfg.a(), cfg.b()), (10, 20));

  let m = inner::ManualNew::new(7);
  let m2 = inner::ManualNew::create(9);
  assert_eq!((m.value(), m2.value()), (7, 9));

  let _ = inner::Unit::new();

  assert!(inner::Role::Admin.is_admin());
  assert!(inner::Role::Guest.is_guest());
  assert_eq!(inner::Role::Admin.as_str(), "Admin");
  assert!("Guest".parse::<inner::Role>().is_ok());
}
