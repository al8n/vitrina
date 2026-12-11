//! Spec §9's `Pool`, with `default(fields)`: an automatic `default` beside a `new` that takes
//! parameters builds field by field, and refuses a field with no default of its own (§10).
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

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

#[derive(Vitrina)]
#[vitrina(
  skip(get),
  new(const),
  new(name = with_capacity, args(cap: usize)),
  try_new(error = ConfigError),
  default(fields),
)]
pub struct Pool {
  #[vitrina(new(ctor = try_new, type = &str, fn = parse_name, try))]
  name: Name,
  #[vitrina(default(value = 8))]
  size: usize,
  #[vitrina(default = Vec::new, new(ctor = with_capacity, init(value = Vec::with_capacity(cap))))]
  items: Vec<Item>,
  #[vitrina(default(value = 3), new(arg))]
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
