//! The options pattern: `new`, `Default` and a field default's generated function and constant
//! share one source, which a user's `#[serde(default = "Options::default_port")]` or
//! `#[arg(default_value_t = Options::DEFAULT_PORT)]` names by hand.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(new, default)]
pub struct Options {
  #[view(default(value = 8080, fn, const))]
  port: u16,
  #[view(default(value = String::from("localhost"), fn))]
  host: String,
}

fn main() {
  let serde_default: fn() -> u16 = Options::default_port;
  assert_eq!(serde_default(), 8080);
  assert_eq!(Options::DEFAULT_PORT, 8080);
  assert_eq!(Options::default_host(), "localhost");

  let options = Options::default();
  assert_eq!((options.port(), options.host()), (8080, "localhost"));
  let options = Options::new();
  assert_eq!(options.port(), Options::DEFAULT_PORT);
}
