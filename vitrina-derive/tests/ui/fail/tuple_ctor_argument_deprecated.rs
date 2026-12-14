#![deny(deprecated)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[allow(deprecated)]
#[deprecated]
fn old() -> Option<Box<Node>> {
  None
}

#[deprecated]
#[derive(View)]
#[view(default(fields), view = none)]
struct Node(#[view(skip, default(value = Some(Box::new(Self(old())))))] Option<Box<Self>>);

fn main() {}
