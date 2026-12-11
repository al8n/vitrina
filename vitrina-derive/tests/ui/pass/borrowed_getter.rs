//! A borrowed field's view is the field's own `&'src str`, which outlives the struct.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
pub struct Token<'src> {
  text: &'src str,
}

fn first_word(source: &str) -> &str {
  let token = Token {
    text: source.split(' ').next().unwrap_or(""),
  };
  token.text()
}

fn main() {
  let source = String::from("hello world");
  assert_eq!(first_word(&source), "hello");
}
