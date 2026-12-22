//! A type's own `visit` under `use vitrina::*`: the glob brings `Nested` and `Keyed` into scope,
//! whose `visit` is not a method, so every method call keeps its meaning.

use std::{rc::Rc, sync::Arc};

use vitrina::*;

#[derive(Debug, PartialEq)]
struct Node(u8);

impl Node {
  fn visit(&self, seen: &mut Vec<u8>) {
    seen.push(self.0);
  }
}

/// A trait of this crate's own, whose method shares the name too.
trait Walk {
  fn visit(&self, seen: &mut Vec<u8>);
}

impl Walk for Option<Node> {
  fn visit(&self, seen: &mut Vec<u8>) {
    if let Some(node) = self {
      node.visit(seen);
    }
  }
}

impl Walk for Vec<Node> {
  fn visit(&self, seen: &mut Vec<u8>) {
    for node in self {
      node.visit(seen);
    }
  }
}

/// A type with no inherent `visit`, reached only through the trait.
struct Leaf(u8);

impl Walk for Leaf {
  fn visit(&self, seen: &mut Vec<u8>) {
    seen.push(self.0);
  }
}

#[test]
fn an_inherent_visit_is_reached_through_every_pointer() {
  let mut seen = Vec::new();
  let node = Node(1);
  node.visit(&mut seen);
  let twice: &&Node = &&Node(2);
  twice.visit(&mut seen);
  let boxed: Box<Node> = Box::new(Node(3));
  boxed.visit(&mut seen);
  let counted: Rc<Node> = Rc::new(Node(4));
  counted.visit(&mut seen);
  let shared: Arc<Node> = Arc::new(Node(5));
  shared.visit(&mut seen);
  assert_eq!(seen, [1, 2, 3, 4, 5]);
}

#[test]
fn a_traits_visit_is_reached_through_every_pointer() {
  let mut seen = Vec::new();
  let leaf = Leaf(1);
  leaf.visit(&mut seen);
  let twice: &&Leaf = &&Leaf(2);
  twice.visit(&mut seen);
  let boxed: Box<Leaf> = Box::new(Leaf(3));
  boxed.visit(&mut seen);
  let counted: Rc<Leaf> = Rc::new(Leaf(4));
  counted.visit(&mut seen);
  let shared: Arc<Leaf> = Arc::new(Leaf(5));
  shared.visit(&mut seen);
  assert_eq!(seen, [1, 2, 3, 4, 5]);
}

#[test]
fn a_traits_visit_is_reached_on_an_option_and_a_vec() {
  let mut seen = Vec::new();
  let maybe: Option<Node> = Some(Node(1));
  maybe.visit(&mut seen);
  let list: Vec<Node> = vec![Node(2), Node(3)];
  list.visit(&mut seen);
  assert_eq!(seen, [1, 2, 3]);
}

#[test]
fn the_glob_brings_the_layer_traits_into_scope() {
  fn is_nullable<L: Layer<Kind = layer::Nullable>>(_: &L) {}

  let maybe = Some(Node(1));
  is_nullable(&maybe);
  let mut seen = Vec::new();
  assert!(!Nested::visit(&maybe, &mut |node| {
    seen.push(node);
    false
  }));
  assert_eq!(seen, [&Node(1)]);
}
