//! The derive expands a struct and an enum through the grammar and the emitters, and what it
//! generates runs against the runtime.

extern crate vitrina_runtime as vitrina;

use vitrina::Vitrina;

#[derive(Vitrina)]
#[vitrina(new)]
struct Point {
  x: u32,
  label: String,
}

#[derive(Vitrina)]
enum Shape {
  Dot,
  Line(u32),
  Rect { w: u32, h: u32 },
}

#[test]
fn a_struct_gets_its_getters_and_its_constructor() {
  let point = Point::new(3, String::from("p"));
  assert_eq!(point.x(), 3);
  assert_eq!(point.label(), "p");
}

#[test]
fn every_variant_shape_gets_its_predicate() {
  let shapes = [Shape::Dot, Shape::Line(1), Shape::Rect { w: 2, h: 3 }];
  assert!(shapes[0].is_dot() && !shapes[0].is_line());
  assert!(shapes[1].is_line() && !shapes[1].is_rect());
  assert!(shapes[2].is_rect() && !shapes[2].is_dot());
  if let Shape::Line(n) = &shapes[1] {
    assert_eq!(*n, 1);
  }
  if let Shape::Rect { w, h } = &shapes[2] {
    assert_eq!(w * h, 6);
  }
}
