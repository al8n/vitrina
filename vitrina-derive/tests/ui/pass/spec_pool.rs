//! A `Pool` with three constructors and an explicit field-by-field `Default`.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Name(pub String);

#[derive(Debug, PartialEq, Eq)]
pub struct Item(pub u8);

#[derive(Debug, PartialEq, Eq)]
pub struct ConfigError;

fn parse_name(s: &str) -> Result<Name, ConfigError> {
  if s.is_empty() {
    Err(ConfigError)
  } else {
    Ok(Name(s.to_owned()))
  }
}

#[derive(View)]
#[view(
  skip(get),
  new(const),
  new(name = with_capacity, args(cap: usize)),
  try_new(error = ConfigError),
  default(fields),
)]
pub struct Pool {
  #[view(new(ctor = try_new, type = &str, fn = parse_name, try))]
  name: Name,
  #[view(default(value = 8))]
  size: usize,
  #[view(default = "Vec::new", new(ctor = with_capacity, init(value = Vec::with_capacity(cap))))]
  items: Vec<Item>,
  #[view(default(value = 3), new(arg))]
  retries: u32,
}

const fn make_const_pool() -> Pool {
  Pool::new(Name(String::new()), 5)
}

fn main() {
  let p = make_const_pool();
  assert_eq!((p.size, p.retries, p.items.len()), (8, 5, 0));

  let p = Pool::with_capacity(Name(String::from("main")), 2, 16);
  assert_eq!((p.name.0.as_str(), p.size, p.retries), ("main", 8, 2));
  assert!(p.items.capacity() >= 16);

  let p = Pool::try_new("db", 4).unwrap();
  assert_eq!((p.name.0.as_str(), p.size, p.retries), ("db", 8, 4));
  assert_eq!(Pool::try_new("", 1).err(), Some(ConfigError));

  let d = Pool::default();
  assert_eq!((d.name.0.as_str(), d.size, d.retries), ("", 8, 3));
}
