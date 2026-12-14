#![deny(deprecated)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[deprecated]
#[derive(PartialEq, View)]
#[view(new(args(input: Self)), view = none)]
struct Flag(#[view(skip, new(init(value = input == Flag(true))))] bool);

fn main() {}
