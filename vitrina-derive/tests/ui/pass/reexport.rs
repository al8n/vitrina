//! `crate = …` sends every generated path through a re-export. This case names no `vitrina`
//! crate, so a generated path that reached `::vitrina` would not resolve.
#![allow(dead_code)]

mod reexport {
  pub use vitrina_runtime as vitrina;
}

use reexport::vitrina::View;

#[derive(View)]
#[view(crate = crate::reexport::vitrina, new, setter, get(const))]
pub struct Config {
  port: u16,
  #[view(get(const = false), default(value = String::from("local"), fn))]
  host: String,
  #[view(get(const = false), mut)]
  tags: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, View)]
#[view(crate = crate::reexport::vitrina, as_str, display, from_str, rename_all = "snake_case")]
pub enum Mode {
  Fast,
  Slow,
}

fn view_config(config: &Config) -> View<'_, Config> {
  <Config as reexport::vitrina::Viewable>::view(config)
}

fn main() {
  let mut config = Config::new(8080, Vec::new());
  assert_eq!((config.port(), config.host()), (8080, "local"));
  config.set_port(1).set_host(String::from("edge"));
  config.tags_mut().fill(0);
  assert_eq!((config.port(), config.host()), (1, "edge"));
  assert_eq!(Config::default_host(), "local");
  let view: View<'_, Config> = view_config(&config);
  assert_eq!(view.port(), 1);

  assert_eq!(Mode::Slow.as_str(), "slow");
  assert_eq!(Mode::Fast.to_string(), "fast");
  assert_eq!("slow".parse::<Mode>().ok(), Some(Mode::Slow));
}
