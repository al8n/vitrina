use vitrina_derive::Vitrina;

#[derive(Vitrina)]
pub struct Point {
  #[vitrina(skip)]
  pub x: u32,
}

fn main() {}
