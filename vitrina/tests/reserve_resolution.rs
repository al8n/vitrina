//! Method resolution for the reservation and capacity-hint trait methods in a downstream crate
//! with `Sequence`, `Mapping` and `Set` all in scope at once.
//!
//! Inherent methods with the same names (`Vec::reserve_exact`, `SmallVec::reserve_exact`,
//! `ArrayVec::remaining_capacity`, `HashMap::reserve`, `IndexMap::reserve`, `HashSet::reserve`,
//! `IndexSet::reserve`) take precedence over the trait methods, so existing callers see no
//! ambiguity and generic callers reach the trait impls directly.

use vitrina::{Mapping, Sequence, Set};

fn reserve_seq<S: Sequence>(seq: &mut S, additional: usize) {
  seq.reserve_exact(additional);
}

fn remaining_seq<S: Sequence>(seq: &S) -> Option<usize> {
  seq.remaining_capacity()
}

fn reserve_map<M: Mapping>(map: &mut M, additional: usize) {
  map.reserve(additional);
}

fn reserve_set<S: Set>(set: &mut S, additional: usize) {
  set.reserve(additional);
}

// Downstream types whose inherent methods share the trait names, with distinct return types or
// counters so the test proves which method resolved rather than merely that both compile.
struct CustomSeq {
  items: Vec<u8>,
  inherent_reserve: usize,
  trait_reserve: usize,
}

impl CustomSeq {
  fn reserve_exact(&mut self, additional: usize) {
    self.inherent_reserve += additional;
  }

  fn remaining_capacity(&self) -> usize {
    42
  }
}

impl Sequence for CustomSeq {
  type Item = u8;

  fn as_slice(&self) -> &[u8] {
    self.items.as_slice()
  }

  fn as_mut_slice(&mut self) -> &mut [u8] {
    self.items.as_mut_slice()
  }

  fn push(&mut self, item: u8) {
    self.items.push(item);
  }

  fn insert(&mut self, index: usize, item: u8) {
    self.items.insert(index, item);
  }

  fn remove(&mut self, index: usize) -> u8 {
    self.items.remove(index)
  }

  fn pop(&mut self) -> Option<u8> {
    self.items.pop()
  }

  fn retain<P: FnMut(&u8) -> bool>(&mut self, pred: P) {
    self.items.retain(pred);
  }

  fn truncate(&mut self, len: usize) {
    self.items.truncate(len);
  }

  fn reserve_exact(&mut self, additional: usize) {
    self.trait_reserve += additional;
  }

  fn remaining_capacity(&self) -> Option<usize> {
    Some(7)
  }
}

struct CustomMap {
  inherent_reserve: usize,
  trait_reserve: usize,
}

impl CustomMap {
  fn reserve(&mut self, additional: usize) {
    self.inherent_reserve += additional;
  }
}

impl Mapping for CustomMap {
  type Key = u8;
  type Value = u8;

  fn len(&self) -> usize {
    0
  }

  fn insert(&mut self, _key: u8, _value: u8) -> Option<u8> {
    None
  }

  fn retain<P: FnMut(&u8, &mut u8) -> bool>(&mut self, _pred: P) {}

  fn clear(&mut self) {}

  fn reserve(&mut self, additional: usize) {
    self.trait_reserve += additional;
  }
}

struct CustomSet {
  inherent_reserve: usize,
  trait_reserve: usize,
}

impl CustomSet {
  fn reserve(&mut self, additional: usize) {
    self.inherent_reserve += additional;
  }
}

impl Set for CustomSet {
  type Member = u8;

  fn len(&self) -> usize {
    0
  }

  fn insert(&mut self, _member: u8) -> bool {
    false
  }

  fn retain<P: FnMut(&u8) -> bool>(&mut self, _pred: P) {}

  fn clear(&mut self) {}

  fn reserve(&mut self, additional: usize) {
    self.trait_reserve += additional;
  }
}

#[test]
fn inherent_methods_take_precedence_over_trait_methods() {
  let mut seq = CustomSeq {
    items: Vec::new(),
    inherent_reserve: 0,
    trait_reserve: 0,
  };
  seq.reserve_exact(3);
  Sequence::reserve_exact(&mut seq, 5);
  reserve_seq(&mut seq, 7);
  assert_eq!(seq.inherent_reserve, 3);
  assert_eq!(seq.trait_reserve, 12);

  let inherent_rem: usize = seq.remaining_capacity();
  let trait_rem: Option<usize> = Sequence::remaining_capacity(&seq);
  assert_eq!(inherent_rem, 42);
  assert_eq!(trait_rem, Some(7));
  assert_eq!(remaining_seq(&seq), Some(7));

  let mut map = CustomMap {
    inherent_reserve: 0,
    trait_reserve: 0,
  };
  map.reserve(4);
  Mapping::reserve(&mut map, 6);
  reserve_map(&mut map, 8);
  assert_eq!(map.inherent_reserve, 4);
  assert_eq!(map.trait_reserve, 14);

  let mut set = CustomSet {
    inherent_reserve: 0,
    trait_reserve: 0,
  };
  set.reserve(2);
  Set::reserve(&mut set, 9);
  reserve_set(&mut set, 11);
  assert_eq!(set.inherent_reserve, 2);
  assert_eq!(set.trait_reserve, 20);
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[test]
fn vec_and_btree_method_resolution() {
  use std::collections::{BTreeMap, BTreeSet};

  let mut vec = Vec::<u8>::new();
  vec.reserve_exact(8);
  assert!(vec.capacity() >= 8);
  Sequence::reserve_exact(&mut vec, 24);
  assert!(vec.capacity() >= 24);
  reserve_seq(&mut vec, 48);
  assert!(vec.capacity() >= 48);
  assert_eq!(vec.remaining_capacity(), None);
  assert_eq!(Sequence::remaining_capacity(&vec), None);
  assert_eq!(remaining_seq(&vec), None);

  let mut map = BTreeMap::<u8, u8>::new();
  map.reserve(16);
  Mapping::reserve(&mut map, 16);
  reserve_map(&mut map, 16);
  assert!(map.is_empty());

  let mut set = BTreeSet::<u8>::new();
  set.reserve(16);
  Set::reserve(&mut set, 16);
  reserve_set(&mut set, 16);
  assert!(set.is_empty());
}

#[cfg(feature = "std")]
#[test]
fn hash_collections_method_resolution() {
  use std::collections::{HashMap, HashSet};

  let mut map = HashMap::<u8, u8>::new();
  map.reserve(8);
  assert!(map.capacity() >= 8);
  Mapping::reserve(&mut map, 32);
  assert!(map.capacity() >= 32);
  reserve_map(&mut map, 64);
  assert!(map.capacity() >= 64);

  let mut set = HashSet::<u8>::new();
  set.reserve(8);
  assert!(set.capacity() >= 8);
  Set::reserve(&mut set, 32);
  assert!(set.capacity() >= 32);
  reserve_set(&mut set, 64);
  assert!(set.capacity() >= 64);
}

#[cfg(feature = "smallvec_1")]
#[test]
fn smallvec_method_resolution() {
  let mut sv = smallvec_1::SmallVec::<[u8; 4]>::new();
  sv.reserve_exact(4);
  assert!(!sv.spilled());
  sv.reserve_exact(16);
  assert!(sv.spilled());
  assert!(sv.capacity() >= 16);
  Sequence::reserve_exact(&mut sv, 32);
  assert!(sv.capacity() >= 32);
  reserve_seq(&mut sv, 64);
  assert!(sv.capacity() >= 64);
  assert_eq!(sv.remaining_capacity(), None);
  assert_eq!(Sequence::remaining_capacity(&sv), None);
  assert_eq!(remaining_seq(&sv), None);
}

#[cfg(feature = "arrayvec_0_7")]
#[test]
fn arrayvec_method_resolution() {
  let mut av = arrayvec_0_7::ArrayVec::<u8, 8>::new();
  av.push(1);
  // Inherent `ArrayVec::remaining_capacity` returns `usize` and takes precedence over `Sequence`.
  let inherent: usize = av.remaining_capacity();
  assert_eq!(inherent, 7);
  let via_trait: Option<usize> = Sequence::remaining_capacity(&av);
  assert_eq!(via_trait, Some(7));
  assert_eq!(remaining_seq(&av), Some(7));
  av.reserve_exact(100);
  Sequence::reserve_exact(&mut av, 100);
  reserve_seq(&mut av, 100);
  assert_eq!(av.as_slice(), &[1]);
}

#[cfg(feature = "indexmap_2")]
#[test]
fn indexmap_method_resolution() {
  use core::hash::{BuildHasherDefault, Hasher};

  struct Fnv(u64);

  impl Default for Fnv {
    fn default() -> Self {
      Self(0xcbf2_9ce4_8422_2325)
    }
  }

  impl Hasher for Fnv {
    fn finish(&self) -> u64 {
      self.0
    }

    fn write(&mut self, bytes: &[u8]) {
      for byte in bytes {
        self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
      }
    }
  }

  type State = BuildHasherDefault<Fnv>;

  let mut map = indexmap_2::IndexMap::<u8, u8, State>::default();
  map.reserve(8);
  assert!(map.capacity() >= 8);
  Mapping::reserve(&mut map, 32);
  assert!(map.capacity() >= 32);
  reserve_map(&mut map, 64);
  assert!(map.capacity() >= 64);

  let mut set = indexmap_2::IndexSet::<u8, State>::default();
  set.reserve(8);
  assert!(set.capacity() >= 8);
  Set::reserve(&mut set, 32);
  assert!(set.capacity() >= 32);
  reserve_set(&mut set, 64);
  assert!(set.capacity() >= 64);

  // Even when the key lacks `Hash + Eq` (so `Mapping` does not apply), inherent `IndexMap::reserve`
  // still resolves cleanly with `Mapping` in scope.
  struct NoHash;
  let _key = NoHash;
  let mut unhashable = indexmap_2::IndexMap::<NoHash, u8, State>::default();
  unhashable.reserve(8);
  assert!(unhashable.capacity() >= 8);
}
