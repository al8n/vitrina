//! The layer traits as a downstream crate meets them: the kind, the inside and the walk of each
//! type that has an impl, an alias, a type of this crate's own, and dispatch on the kind.

use vitrina::{Layer, Nested, layer};

fn kind_is<K: layer::Kind, L: Layer<Kind = K> + ?Sized>() {}

fn inside_is<I: ?Sized, L: Nested<Inside = I> + ?Sized>() {}

/// Every value inside, in the order of the walk, borrowed for as long as the container is.
fn inside<L: Nested + ?Sized>(container: &L) -> Vec<&L::Inside> {
  let mut seen = Vec::new();
  let stopped = Nested::visit(container, &mut |value| {
    seen.push(value);
    false
  });
  assert!(!stopped);
  seen
}

/// How many values a walk sees when it is told to stop at `stop`, counted from one.
fn walked_until<L: Nested + ?Sized>(container: &L, stop: usize) -> usize {
  let mut seen = 0;
  let stopped = Nested::visit(container, &mut |_| {
    seen += 1;
    seen == stop
  });
  assert!(stopped);
  seen
}

#[test]
fn option() {
  kind_is::<layer::Nullable, Option<u8>>();
  inside_is::<u8, Option<u8>>();
  assert_eq!(inside(&Some(1_u8)), [&1]);
  assert!(inside(&None::<u8>).is_empty());
  assert_eq!(walked_until(&Some(1_u8), 1), 1);
}

#[test]
fn slice_and_array() {
  kind_is::<layer::List, [u8]>();
  inside_is::<u8, [u8]>();
  kind_is::<layer::List, [u8; 3]>();
  inside_is::<u8, [u8; 3]>();

  let array = [3_u8, 1, 2];
  assert_eq!(inside(&array), [&3, &1, &2]);
  assert_eq!(walked_until(&array, 2), 2);
  let slice: &[u8] = &array;
  assert_eq!(inside(slice), [&3, &1, &2]);
  assert_eq!(walked_until(slice, 2), 2);
}

#[test]
fn references() {
  kind_is::<layer::Pointer, &str>();
  inside_is::<str, &str>();
  kind_is::<layer::Pointer, &mut [u8]>();
  inside_is::<[u8], &mut [u8]>();

  let text: &str = "ab";
  assert_eq!(inside(&text), ["ab"]);
  assert_eq!(walked_until(&text, 1), 1);
  let mut array = [1_u8, 2];
  let exclusive: &mut [u8] = &mut array;
  assert_eq!(inside(&exclusive), [&[1_u8, 2][..]]);
  assert_eq!(walked_until(&exclusive, 1), 1);
}

#[test]
fn a_type_of_this_crate() {
  struct Pair(u8, u8);

  impl Layer for Pair {
    type Kind = layer::List;
  }

  impl Nested for Pair {
    type Inside = u8;

    fn visit<'a>(this: &'a Self, f: &mut dyn FnMut(&'a u8) -> bool) -> bool {
      f(&this.0) || f(&this.1)
    }
  }

  assert_eq!(inside(&Pair(1, 2)), [&1, &2]);
  assert_eq!(walked_until(&Pair(1, 2), 1), 1);
}

#[cfg(any(feature = "std", feature = "alloc", feature = "indexmap_2"))]
mod keyed {
  use vitrina::{Keyed, layer};

  pub fn entries_are<K: ?Sized, V: ?Sized, L: Keyed<Key = K, Value = V> + ?Sized>() {
    super::kind_is::<layer::Map, L>();
  }

  pub fn entries<L: Keyed + ?Sized>(container: &L) -> Vec<(&L::Key, &L::Value)> {
    let mut seen = Vec::new();
    let stopped = Keyed::visit(container, &mut |key, value| {
      seen.push((key, value));
      false
    });
    assert!(!stopped);
    seen
  }

  pub fn walked_until<L: Keyed + ?Sized>(container: &L, stop: usize) -> usize {
    let mut seen = 0;
    let stopped = Keyed::visit(container, &mut |_, _| {
      seen += 1;
      seen == stop
    });
    assert!(stopped);
    seen
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod heap {
  use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
  };

  use vitrina::Keyed;

  use super::{
    Layer, Nested, inside, inside_is, keyed, keyed::entries_are, kind_is, layer, walked_until,
  };

  #[derive(Debug, PartialEq)]
  struct Timestamp(u64);

  type Times = Vec<Timestamp>;
  type Tags = BTreeMap<String, Vec<u8>>;
  type MaybeTags = Option<Tags>;

  #[test]
  fn vec() {
    kind_is::<layer::List, Vec<u8>>();
    inside_is::<u8, Vec<u8>>();
    let list = vec![3_u8, 1, 2];
    assert_eq!(inside(&list), [&3, &1, &2]);
    assert_eq!(walked_until(&list, 2), 2);
  }

  #[test]
  fn btree_set() {
    kind_is::<layer::Set, BTreeSet<u8>>();
    inside_is::<u8, BTreeSet<u8>>();
    let set = BTreeSet::from([3_u8, 1, 2]);
    assert_eq!(inside(&set), [&1, &2, &3]);
    assert_eq!(walked_until(&set, 2), 2);
  }

  #[test]
  fn btree_map() {
    entries_are::<u8, char, BTreeMap<u8, char>>();
    let map = BTreeMap::from([(2_u8, 'b'), (1, 'a')]);
    assert_eq!(keyed::entries(&map), [(&1, &'a'), (&2, &'b')]);
    assert_eq!(keyed::walked_until(&map, 1), 1);
  }

  #[test]
  fn pointers() {
    kind_is::<layer::Pointer, Box<str>>();
    inside_is::<str, Box<str>>();
    let boxed: Box<str> = Box::from("ab");
    assert_eq!(inside(&boxed), ["ab"]);
    assert_eq!(walked_until(&boxed, 1), 1);

    kind_is::<layer::Pointer, Rc<str>>();
    inside_is::<str, Rc<str>>();
    let shared: Rc<str> = Rc::from("ab");
    assert_eq!(inside(&shared), ["ab"]);
    assert_eq!(walked_until(&shared, 1), 1);
  }

  #[cfg(target_has_atomic = "ptr")]
  #[test]
  fn arc() {
    use std::sync::Arc;

    kind_is::<layer::Pointer, Arc<str>>();
    inside_is::<str, Arc<str>>();
    let shared: Arc<str> = Arc::from("ab");
    assert_eq!(inside(&shared), ["ab"]);
    assert_eq!(walked_until(&shared, 1), 1);
  }

  #[test]
  fn an_alias_shows_its_layers() {
    kind_is::<layer::List, Times>();
    inside_is::<Timestamp, Times>();
    let times: Times = vec![Timestamp(1)];
    assert_eq!(inside(&times), [&Timestamp(1)]);

    entries_are::<String, Vec<u8>, Tags>();
    inside_is::<u8, <Tags as Keyed>::Value>();
    kind_is::<layer::Nullable, MaybeTags>();
    entries_are::<String, Vec<u8>, <MaybeTags as Nested>::Inside>();
  }

  #[test]
  fn a_walk_goes_down_a_recursive_type() {
    struct Tree {
      value: u32,
      children: Vec<Tree>,
      next: Option<Box<Tree>>,
    }

    fn walk(tree: &Tree, f: &mut dyn FnMut(u32) -> bool) -> bool {
      f(tree.value)
        || Nested::visit(&tree.children, &mut |child| walk(child, f))
        || Nested::visit(&tree.next, &mut |next| {
          Nested::visit(next, &mut |next| walk(next, f))
        })
    }

    fn leaf(value: u32) -> Tree {
      Tree {
        value,
        children: Vec::new(),
        next: None,
      }
    }

    let tree = Tree {
      value: 1,
      children: vec![leaf(2), leaf(3)],
      next: Some(Box::new(leaf(4))),
    };
    let mut seen = Vec::new();
    assert!(!walk(&tree, &mut |value| {
      seen.push(value);
      false
    }));
    assert_eq!(seen, [1, 2, 3, 4]);
    assert!(walk(&tree, &mut |value| value == 3));
  }

  // One blanket impl over `Layer`, with the kind as the parameter of a helper trait, reaches every
  // kind.
  trait Describe {
    fn describe() -> &'static str;
  }

  trait DescribeAs<K> {
    fn describe_as() -> &'static str;
  }

  impl<T: Layer + DescribeAs<<T as Layer>::Kind> + ?Sized> Describe for T {
    fn describe() -> &'static str {
      <T as DescribeAs<<T as Layer>::Kind>>::describe_as()
    }
  }

  macro_rules! describe {
    ($($kind:ident: $bound:ident),+ $(,)?) => {
      $(
        impl<T: $bound<Kind = layer::$kind> + ?Sized> DescribeAs<layer::$kind> for T {
          fn describe_as() -> &'static str {
            stringify!($kind)
          }
        }
      )+
    };
  }

  describe!(Nullable: Nested, List: Nested, Set: Nested, Pointer: Nested, Map: Keyed);

  #[test]
  fn one_blanket_impl_reaches_every_kind() {
    assert_eq!(<MaybeTags as Describe>::describe(), "Nullable");
    assert_eq!(<[u8] as Describe>::describe(), "List");
    assert_eq!(<BTreeSet<u8> as Describe>::describe(), "Set");
    assert_eq!(<Rc<str> as Describe>::describe(), "Pointer");
    assert_eq!(<Tags as Describe>::describe(), "Map");
  }
}

#[cfg(feature = "std")]
mod hash {
  use std::collections::{HashMap, HashSet};

  use super::{inside, inside_is, keyed, kind_is, layer, walked_until};

  #[test]
  fn hash_set() {
    kind_is::<layer::Set, HashSet<u8>>();
    inside_is::<u8, HashSet<u8>>();
    let set = HashSet::from([3_u8, 1, 2]);
    let mut seen = inside(&set);
    seen.sort();
    assert_eq!(seen, [&1, &2, &3]);
    assert_eq!(walked_until(&set, 2), 2);
  }

  #[test]
  fn hash_map() {
    keyed::entries_are::<u8, char, HashMap<u8, char>>();
    let map = HashMap::from([(2_u8, 'b'), (1, 'a')]);
    let mut seen = keyed::entries(&map);
    seen.sort();
    assert_eq!(seen, [(&1, &'a'), (&2, &'b')]);
    assert_eq!(keyed::walked_until(&map, 1), 1);
  }
}

#[cfg(feature = "smallvec_1")]
#[test]
fn smallvec() {
  use smallvec_1::SmallVec;

  kind_is::<layer::List, SmallVec<[u8; 2]>>();
  inside_is::<u8, SmallVec<[u8; 2]>>();
  let list: SmallVec<[u8; 2]> = [3_u8, 1, 2].into_iter().collect();
  assert_eq!(inside(&list), [&3, &1, &2]);
  assert_eq!(walked_until(&list, 2), 2);
}

#[cfg(feature = "arrayvec_0_7")]
#[test]
fn arrayvec() {
  use arrayvec_0_7::ArrayVec;

  kind_is::<layer::List, ArrayVec<u8, 4>>();
  inside_is::<u8, ArrayVec<u8, 4>>();
  let list: ArrayVec<u8, 4> = [3_u8, 1, 2].into_iter().collect();
  assert_eq!(inside(&list), [&3, &1, &2]);
  assert_eq!(walked_until(&list, 2), 2);
}

#[cfg(feature = "indexmap_2")]
mod indexmap {
  use std::hash::{BuildHasherDefault, DefaultHasher};

  use indexmap_2::{IndexMap, IndexSet};

  use super::{inside, inside_is, keyed, kind_is, layer, walked_until};

  // indexmap has no default hasher without its `std` feature.
  type State = BuildHasherDefault<DefaultHasher>;

  #[test]
  fn index_set() {
    kind_is::<layer::Set, IndexSet<u8, State>>();
    inside_is::<u8, IndexSet<u8, State>>();
    let set: IndexSet<u8, State> = [3_u8, 1, 2].into_iter().collect();
    assert_eq!(inside(&set), [&3, &1, &2]);
    assert_eq!(walked_until(&set, 2), 2);
  }

  #[test]
  fn index_map() {
    keyed::entries_are::<u8, char, IndexMap<u8, char, State>>();
    let map: IndexMap<u8, char, State> = [(2_u8, 'b'), (1, 'a')].into_iter().collect();
    assert_eq!(keyed::entries(&map), [(&2, &'b'), (&1, &'a')]);
    assert_eq!(keyed::walked_until(&map, 1), 1);
  }
}
