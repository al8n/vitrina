#![deny(deprecated)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(view = none)]
enum Status {
  #[view(unwrap, try_unwrap)]
  Code(#[deprecated] u16),
  Pending,
}

fn main() {
  if let Status::Code(value) = Status::Code(1) {
    let _ = value;
  }
}
