//! A `Server` with fallible port conversions and generated accessors.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use core::{num::ParseIntError, time::Duration};

use vitrina::View;

fn parse_port(s: &str) -> Result<u16, ParseIntError> {
  s.parse()
}

#[derive(View)]
#[view(setter, with)]
pub struct Server {
  #[view(
    get(const),
    setter(const),
    setter(name = set_port_str, type = &str, fn = parse_port, try, error = ParseIntError),
    with(name = with_port_str, type = &str, fn = parse_port, try, error = ParseIntError),
  )]
  port: u16,
  #[view(
    setter(into),
    with(into, rename = named),
    get(name = name_bytes, type = &[u8], fn = String::as_bytes, const),
  )]
  name: String,
  #[view(setter(type = Duration, fn = Some), clear, skip(with))]
  timeout: Option<Duration>,
}

const fn port_of(server: &Server) -> u16 {
  server.port()
}

fn main() {
  let mut server = Server {
    port: 80,
    name: String::from("main"),
    timeout: None,
  };
  server.set_port(8080);
  assert_eq!(port_of(&server), 8080);
  assert!(server.set_port_str("nope").is_err());
  assert!(server.set_port_str("443").is_ok());
  assert_eq!(server.port(), 443);

  server.set_name("edge").set_timeout(Duration::from_secs(5));
  assert_eq!(server.name(), "edge");
  assert_eq!(server.name_bytes(), b"edge");
  assert_eq!(server.timeout(), Some(Duration::from_secs(5)));
  server.clear_timeout();
  assert_eq!(server.timeout(), None);

  let server = server
    .with_port(1)
    .named("renamed")
    .with_port_str("2")
    .unwrap();
  assert_eq!((server.port(), server.name()), (2, "renamed"));
}
