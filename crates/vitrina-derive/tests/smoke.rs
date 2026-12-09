use vitrina_derive::Vitrina;

#[allow(dead_code)]
#[derive(Vitrina)]
struct Point {
  #[vitrina(skip)]
  x: u32,
}

#[allow(dead_code)]
#[derive(Vitrina)]
#[vitrina(crate = "self")]
enum Shape {
  Dot,
  Line(u32),
}

#[test]
fn the_derive_accepts_the_helper_attribute_and_expands_to_nothing() {
  let _ = Shape::Dot;
}
