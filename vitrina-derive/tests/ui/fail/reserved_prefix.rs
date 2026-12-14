#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::View;

#[derive(View)]
#[view(new(args(__vitrina_extra: u8)))]
pub struct S;

fn main() {}
