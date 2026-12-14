#![deny(deprecated)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[deprecated]
#[derive(View)]
#[view(default(fields), view = none)]
struct Node(
  #[view(
    skip,
    default(value = {
      #[deprecated]
      #[allow(non_snake_case)]
      fn Node(value: usize) -> usize {
        value
      }
      Node(1)
    })
  )]
  usize,
);

fn main() {}
