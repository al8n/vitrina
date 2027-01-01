//! `#[vitrina::variants]`: the structs it writes, constructed, read and derived for.

use core::fmt;
use std::{
  collections::{BTreeSet, HashSet},
  io,
};

use vitrina::View;

#[vitrina::variants]
#[derive(Clone, Debug, PartialEq, Eq, View)]
#[view(unwrap, try_unwrap)]
pub enum ModelError {
  /// The key has another size than was said.
  KeySize {
    definition: String,
    has: usize,
  },
  Empty,
  Io(io::ErrorKind),
}

impl fmt::Display for ModelError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::KeySize(error) => write!(f, "`{}` has {}", error.definition(), error.has()),
      Self::Empty => f.write_str("empty"),
      Self::Io(kind) => write!(f, "{kind}"),
    }
  }
}

impl std::error::Error for ModelError {}

#[test]
fn a_variant_holds_its_struct() {
  let error = ModelError::KeySize(KeySize::new(String::from("user"), 3));
  assert_eq!(error.to_string(), "`user` has 3");
  assert!(error.is_key_size());
  assert_eq!(error.unwrap_key_size_ref().has(), 3);
  assert_eq!(error.clone(), error);
  assert_eq!(error.unwrap_key_size().definition(), "user");
  assert_eq!(
    ModelError::Empty.try_unwrap_key_size(),
    Err(ModelError::Empty)
  );
  assert_eq!(
    ModelError::Io(io::ErrorKind::NotFound).unwrap_io(),
    io::ErrorKind::NotFound
  );
}

mod options {
  #[vitrina::variants(prefix = Model, suffix = "Event", derive(Default), view(new, setter))]
  #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
  pub(super) enum Event {
    Key {
      code: u32,
    },
    #[variant(rename = Resized, view(new(name = of)))]
    Resize {
      #[view(with)]
      width: u16,
      #[view(rename = tall, setter)]
      height: u16,
    },
  }
}

#[test]
fn options_change_the_structs() {
  let mut key = options::ModelKeyEvent::default();
  key.set_code(7);
  assert_eq!(key, options::ModelKeyEvent::new(7));
  assert_eq!(key.code(), 7);
  let mut resized = options::Resized::of(1, 2).with_width(3);
  resized.set_tall(4);
  assert_eq!((resized.width(), resized.tall()), (3, 4));

  let (key, resize) = (options::Event::Key(key), options::Event::Resize(resized));
  let copy = key;
  assert!(key < resize && copy == key);
  assert_eq!(HashSet::from([key, copy, resize]).len(), 2);
  assert_eq!(BTreeSet::from([resize, key]).first(), Some(&key));
}

mod generics {
  use core::fmt::Debug;

  #[vitrina::variants]
  #[derive(Clone, Debug, PartialEq)]
  pub(super) enum Value<'a, K, V: Clone, const N: usize>
  where
    K: Debug + PartialEq<V>,
  {
    One {
      #[view(get(by = ref))]
      value: V,
    },
    Text {
      text: &'a str,
    },
    Row {
      #[view(get(by = ref))]
      row: [u8; N],
    },
    Pair {
      #[view(get(by = ref))]
      key: K,
      #[view(get(by = ref))]
      value: V,
    },
    Plain {
      size: u8,
    },
  }

  #[vitrina::variants]
  #[derive(Clone, Debug, PartialEq, Eq)]
  pub(super) enum Tree<T> {
    Leaf,
    Node {
      #[view(get(by = ref))]
      left: Box<Self>,
      #[view(get(by = ref))]
      value: T,
      #[view(get(by = ref))]
      right: Box<Self>,
    },
  }

  impl<T: Copy + core::iter::Sum> Tree<T> {
    pub(super) fn sum(&self) -> T {
      match self {
        Self::Leaf => core::iter::empty::<T>().sum(),
        Self::Node(node) => [node.left().sum(), *node.value(), node.right().sum()]
          .into_iter()
          .sum(),
      }
    }
  }
}

#[test]
fn a_struct_has_the_parameters_it_uses() {
  use generics::{Node, One, Pair, Plain, Row, Text, Tree, Value};

  let one: One<u8> = One::new(1);
  let text: Text<'_> = Text::new("text");
  let row: Row<2> = Row::new([1, 2]);
  let pair: Pair<u8, u8> = Pair::new(1, 2);
  let plain: Plain = Plain::new(5);
  assert_eq!((one.value(), text.text(), row.row()), (&1, "text", &[1, 2]));
  assert_eq!((pair.key(), pair.value(), plain.size()), (&1, &2, 5));
  let values: [Value<'_, u8, u8, 2>; 5] = [
    Value::One(one),
    Value::Text(text),
    Value::Row(row),
    Value::Pair(pair),
    Value::Plain(plain),
  ];
  assert_eq!(values.clone(), values);

  let leaf = || Box::new(Tree::Leaf);
  let left = Tree::Node(Node::new(leaf(), 1, leaf()));
  let tree: Tree<u8> = Tree::Node(Node::new(Box::new(left), 2, leaf()));
  assert_eq!(tree.sum(), 3);
}

/// The derive of `Default` reads `#[default]` on the unit variant, and no struct takes it.
#[vitrina::variants]
#[derive(Debug, Default, PartialEq, Eq)]
pub enum State {
  #[default]
  Idle,
  Running {
    since: u64,
  },
}

#[test]
fn the_enum_keeps_its_default() {
  assert_eq!(State::default(), State::Idle);
  assert_ne!(State::Running(Running::new(1)), State::Idle);
  assert_eq!(Running::new(1).since(), 1);
}

mod facade {
  pub use vitrina as runtime;
}

mod qualified {
  use super::facade;

  #[facade::runtime::variants(crate = crate::variants::facade::runtime)]
  pub(super) enum Qualified {
    Named { value: u8 },
  }
}

#[test]
fn the_runtime_is_reached_through_a_re_export() {
  let qualified::Qualified::Named(named) = qualified::Qualified::Named(qualified::Named::new(9));
  assert_eq!(named.value(), 9);
}

mod gated {
  #[vitrina::variants]
  #[allow(dead_code)]
  #[deny(missing_docs)]
  pub(super) enum Gated {
    #[cfg(any())]
    Absent { missing: Missing },
    #[cfg(any())]
    Twice { missing: Missing },
    #[cfg(not(any()))]
    Twice {
      #[cfg(any())]
      missing: Missing,
      present: u8,
    },
  }

  #[cfg(any())]
  #[vitrina::variants]
  pub(super) enum Off {
    Gone { missing: Missing },
  }

  #[vitrina::variants]
  #[cfg(any())]
  pub(super) enum OffBelow {
    Gone { missing: Missing },
  }
}

#[test]
fn cfgs_gate_the_structs() {
  let gated::Gated::Twice(twice) = gated::Gated::Twice(gated::Twice::new(3));
  assert_eq!(twice.present(), 3);
}

#[test]
fn it_works_on_an_enum_in_a_function() {
  #[vitrina::variants]
  enum Local {
    Named { value: u8 },
  }
  let Local::Named(named) = Local::Named(Named::new(4));
  assert_eq!(named.value(), 4);
}

#[test]
fn value_path_beside_same_named_type_param_omits_unused_param() {
  const N: usize = 4;

  #[vitrina::variants]
  #[allow(dead_code)]
  enum Packet<N> {
    Fixed {
      #[view(get(by = ref))]
      bytes: [u8; N],
    },
    Other(N),
  }

  let packet: Packet<u16> = Packet::Fixed(Fixed::new([1, 2, 3, 4]));
  assert!(matches!(packet, Packet::Fixed(fixed) if fixed.bytes() == &[1, 2, 3, 4]));
}

#[test]
fn mutually_exclusive_cfg_fields_using_param_compile() {
  #[vitrina::variants]
  #[allow(dead_code)]
  enum Event<T> {
    Progress {
      id: u64,
      #[cfg(unix)]
      #[view(get(by = ref))]
      detail: T,
      #[cfg(not(unix))]
      #[view(get(by = ref))]
      detail: T,
    },
    Split {
      #[cfg(test)]
      #[view(get(by = ref))]
      active: T,
      #[cfg(not(test))]
      #[view(get(by = ref))]
      inactive: T,
    },
    Done(T),
  }

  let event = Event::Progress(Progress::new(1, 42_u8));
  assert!(matches!(event, Event::Progress(p) if p.id() == 1 && *p.detail() == 42));
  let split = Event::Split(Split::new(7_u8));
  assert!(matches!(split, Event::Split(s) if *s.active() == 7));
}
