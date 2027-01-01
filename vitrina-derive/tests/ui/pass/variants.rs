//! `#[variants]` through a re-export. This case names no `vitrina` crate, so a generated path that
//! reached `::vitrina` would not resolve.

mod reexport {
  pub use vitrina_runtime as vitrina;
}

use reexport::vitrina::{View, variants};

#[variants(crate = crate::reexport::vitrina, suffix = Shape)]
#[derive(Debug, PartialEq, View)]
#[view(crate = crate::reexport::vitrina, unwrap)]
pub enum Shape<T> {
  /// A circle.
  Circle {
    #[view(get(by = ref))]
    radius: T,
  },
  #[variant(rename = Oblong, view(new(name = square, args(side: u32)), setter))]
  Rectangle {
    #[view(new(init(value = side)))]
    width: u32,
    #[view(new(init(value = side)))]
    height: u32,
  },
  Point,
}

fn main() {
  let circle = Shape::Circle(CircleShape::new(1.5));
  assert_eq!(circle.unwrap_circle().radius(), &1.5);
  let mut oblong = Oblong::square(2);
  oblong.set_height(3);
  assert_eq!((oblong.width(), oblong.height()), (2, 3));
  assert!(Shape::<u8>::Rectangle(oblong).is_rectangle());
  assert!(Shape::<u8>::Point.is_point());
}
