//! Every variant shape takes the predicates; a newtype takes `unwrap` and `try_unwrap`, which an
//! enum-level entry leaves off the other shapes; a unit enum takes the string forms.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Debug, PartialEq, Eq, Vitrina)]
#[vitrina(unwrap, try_unwrap)]
pub enum Event {
  Tick,
  Key(char),
  Move(i32, i32),
  Resize { w: u32, h: u32 },
}

#[derive(Debug, PartialEq, Eq, Vitrina)]
#[vitrina(as_str, display, from_str, rename_all = "snake_case")]
pub enum Mode {
  Fast,
  #[vitrina(str = "slow-mode", alias = "slow")]
  Slow,
}

fn main() {
  let events = [
    Event::Tick,
    Event::Key('q'),
    Event::Move(1, -1),
    Event::Resize { w: 2, h: 3 },
  ];
  assert!(events[0].is_tick() && !events[0].is_key());
  assert!(events[1].is_key() && !events[1].is_move());
  assert!(events[2].is_move() && events[3].is_resize());
  assert_eq!(*events[1].unwrap_key_ref(), 'q');
  assert_eq!(Event::Key('z').unwrap_key(), 'z');
  assert_eq!(Event::Tick.try_unwrap_key(), Err(Event::Tick));

  assert_eq!(Mode::Slow.as_str(), "slow-mode");
  assert_eq!(Mode::Fast.to_string(), "fast");
  assert_eq!("slow".parse::<Mode>().ok(), Some(Mode::Slow));
  assert_eq!("slow-mode".parse::<Mode>().ok(), Some(Mode::Slow));
  assert!("other".parse::<Mode>().is_err());
}
