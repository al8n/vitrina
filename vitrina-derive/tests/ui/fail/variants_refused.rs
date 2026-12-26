extern crate vitrina_runtime as vitrina;

use vitrina::variants;

#[variants]
struct Struct {
  a: u8,
}

#[variants]
union Union {
  a: u8,
}

#[variants(names = X)]
enum UnknownOption {
  A { a: u8 },
}

#[variants]
enum Empty {
  A {},
}

#[variants]
enum NonExhaustive {
  #[non_exhaustive]
  A { a: u8 },
}

#[variants]
enum Visible {
  A { pub a: u8 },
}

#[variants]
enum VisibleVariant {
  pub A { a: u8 },
}

#[variants]
enum Unit {
  #[variant(rename = X)]
  A,
}

#[variants]
enum Named {
  Named { a: u8 },
}

#[variants]
enum Twice {
  A { a: u8 },
  #[variant(rename = A)]
  B { b: u8 },
}

#[variants]
enum CfgOnlyParam<T> {
  Progress {
    id: u64,
    #[cfg(feature = "detail")]
    detail: T,
  },
  Done(T),
}

#[variants]
enum SelfHidden<SelfHidden> {
  Leaf(SelfHidden),
  Link { next: Box<Self> },
}

fn main() {}
