#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
#[vitrina(new(args(__vitrina_extra: u8)))]
pub struct S;

fn main() {}
