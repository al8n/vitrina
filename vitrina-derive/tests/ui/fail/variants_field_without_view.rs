extern crate vitrina_runtime as vitrina;

pub struct Opaque;

#[vitrina::variants]
pub enum E {
  Held { value: Opaque },
}

fn main() {}
