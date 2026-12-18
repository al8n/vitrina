//! Method resolution and compatibility checks for `Option<C>` collection impls and optional-
//! collection traits with all runtime traits in scope at once.
//!
//! `Option`'s inherent methods (`insert`, `as_slice`, `as_mut_slice`, `map`, `map_or`,
//! `map_or_else`, `is_some_and`, `is_none_or`, `as_deref`, `as_deref_mut`, `replace`, `take`)
//! continue to take precedence over trait methods, and 0.1.2-style generic callers over
//! `Sequence`, `Mapping`, `MapLookup`, `Set` and `SetLookup` compile unchanged for both bare
//! collections and `Option<C>`.

use core::ops::{Deref, DerefMut};

use vitrina::{
  MapLookup, Mapping, OptionalMapping, OptionalSequence, OptionalSet, Sequence, Set, SetLookup,
};

fn seq_roundtrip<S: Sequence<Item = u8>>(seq: &mut S) -> (usize, Option<u8>, Option<usize>) {
  seq.reserve_exact(4);
  seq.push(10);
  seq.insert(0, 5);
  let len = seq.as_slice().len();
  let popped = seq.pop();
  let rem = seq.remaining_capacity();
  (len, popped, rem)
}

fn map_roundtrip<M: MapLookup<u8, Key = u8, Value = u8>>(map: &mut M) -> (usize, Option<u8>) {
  map.reserve(4);
  let _ = map.insert(1, 10);
  let found = map.get(&1).copied();
  let len = map.len();
  (len, found)
}

fn set_roundtrip<S: SetLookup<u8, Member = u8>>(set: &mut S) -> (usize, bool) {
  set.reserve(4);
  let _ = set.insert(7);
  let has = set.contains(&7);
  let len = set.len();
  (len, has)
}

#[derive(Default, Debug, PartialEq, Eq)]
struct CustomSeq {
  items: Vec<u8>,
}

impl Deref for CustomSeq {
  type Target = [u8];

  fn deref(&self) -> &[u8] {
    &self.items
  }
}

impl DerefMut for CustomSeq {
  fn deref_mut(&mut self) -> &mut [u8] {
    &mut self.items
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

  fn remaining_capacity(&self) -> Option<usize> {
    Some(16usize.saturating_sub(self.items.len()))
  }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct CustomMap {
  entries: Vec<(u8, u8)>,
}

impl Mapping for CustomMap {
  type Key = u8;
  type Value = u8;

  fn len(&self) -> usize {
    self.entries.len()
  }

  fn insert(&mut self, key: u8, value: u8) -> Option<u8> {
    if let Some((_, slot)) = self.entries.iter_mut().find(|(k, _)| *k == key) {
      return Some(core::mem::replace(slot, value));
    }
    self.entries.push((key, value));
    None
  }

  fn retain<P: FnMut(&u8, &mut u8) -> bool>(&mut self, mut pred: P) {
    self.entries.retain_mut(|(k, v)| pred(k, v));
  }

  fn clear(&mut self) {
    self.entries.clear();
  }
}

impl MapLookup<u8> for CustomMap {
  fn get(&self, key: &u8) -> Option<&u8> {
    self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
  }

  fn get_mut(&mut self, key: &u8) -> Option<&mut u8> {
    self
      .entries
      .iter_mut()
      .find(|(k, _)| k == key)
      .map(|(_, v)| v)
  }

  fn contains_key(&self, key: &u8) -> bool {
    self.entries.iter().any(|(k, _)| k == key)
  }

  fn remove(&mut self, key: &u8) -> Option<u8> {
    let pos = self.entries.iter().position(|(k, _)| k == key)?;
    Some(self.entries.remove(pos).1)
  }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct CustomSet {
  members: Vec<u8>,
}

impl Set for CustomSet {
  type Member = u8;

  fn len(&self) -> usize {
    self.members.len()
  }

  fn insert(&mut self, member: u8) -> bool {
    if self.members.contains(&member) {
      return false;
    }
    self.members.push(member);
    true
  }

  fn retain<P: FnMut(&u8) -> bool>(&mut self, pred: P) {
    self.members.retain(pred);
  }

  fn clear(&mut self) {
    self.members.clear();
  }
}

impl SetLookup<u8> for CustomSet {
  fn contains(&self, member: &u8) -> bool {
    self.members.contains(member)
  }

  fn remove(&mut self, member: &u8) -> bool {
    let Some(pos) = self.members.iter().position(|m| m == member) else {
      return false;
    };
    self.members.remove(pos);
    true
  }
}

struct NonDefaultSeq(Vec<u8>);

impl Sequence for NonDefaultSeq {
  type Item = u8;

  fn as_slice(&self) -> &[u8] {
    self.0.as_slice()
  }

  fn as_mut_slice(&mut self) -> &mut [u8] {
    self.0.as_mut_slice()
  }

  fn push(&mut self, item: u8) {
    self.0.push(item);
  }

  fn insert(&mut self, index: usize, item: u8) {
    self.0.insert(index, item);
  }

  fn remove(&mut self, index: usize) -> u8 {
    self.0.remove(index)
  }

  fn pop(&mut self) -> Option<u8> {
    self.0.pop()
  }

  fn retain<P: FnMut(&u8) -> bool>(&mut self, pred: P) {
    self.0.retain(pred);
  }

  fn truncate(&mut self, len: usize) {
    self.0.truncate(len);
  }
}

#[test]
fn option_inherent_methods_retain_precedence() {
  let mut opt: Option<CustomSeq> = None;

  // `Option::as_slice` returns `&[CustomSeq]`, not `&[u8]`.
  let inherent_slice: &[CustomSeq] = opt.as_slice();
  assert!(inherent_slice.is_empty());
  let trait_slice: &[u8] = Sequence::as_slice(&opt);
  assert!(trait_slice.is_empty());

  // `Option::insert` takes `CustomSeq` and returns `&mut CustomSeq`.
  let inserted: &mut CustomSeq = opt.insert(CustomSeq { items: vec![1, 2] });
  assert_eq!(inserted.items, [1, 2]);

  // `Option::as_mut_slice` returns `&mut [CustomSeq]`.
  let inherent_mut: &mut [CustomSeq] = opt.as_mut_slice();
  assert_eq!(inherent_mut.len(), 1);
  let trait_mut: &mut [u8] = Sequence::as_mut_slice(&mut opt);
  assert_eq!(trait_mut, &[1, 2]);

  // `Option::as_deref` / `as_deref_mut` resolve to inherent `Option` methods.
  let deref_ro: Option<&[u8]> = opt.as_deref();
  assert_eq!(deref_ro, Some(&[1u8, 2][..]));
  let deref_rw: Option<&mut [u8]> = opt.as_deref_mut();
  assert_eq!(deref_rw.map(|s| s.len()), Some(2));

  // `Option::is_some_and` and `Option::is_none_or` take `CustomSeq` by value (consuming `Option`),
  // whereas `OptionalSequence` borrows `&CustomSeq`.
  let borrowed_check: bool = OptionalSequence::is_some_and(&opt, |c| c.items.len() == 2);
  assert!(borrowed_check);
  let borrowed_none_or: bool = OptionalSequence::is_none_or(&opt, |c| c.items[0] == 1);
  assert!(borrowed_none_or);

  // `Option::replace` takes `CustomSeq` and returns `Option<CustomSeq>`.
  let prev: Option<CustomSeq> = opt.replace(CustomSeq { items: vec![9] });
  assert_eq!(prev, Some(CustomSeq { items: vec![1, 2] }));

  // `Option::map`, `map_or`, `map_or_else` consume `Option<CustomSeq>` by value.
  let mapped: Option<usize> = OptionalSequence::map(&opt, |c| c.items.len());
  assert_eq!(mapped, Some(1));
  let consumed_map: Option<Vec<u8>> = opt.map(|c| c.items);
  assert_eq!(consumed_map, Some(vec![9]));

  let owned: Option<CustomSeq> = Some(CustomSeq { items: vec![3, 4] });
  assert!(owned.is_some_and(|c| c.items == [3, 4]));
  let owned_none: Option<CustomSeq> = None;
  assert!(owned_none.is_none_or(|c| c.items.is_empty()));

  let owned_or: usize = Some(CustomSeq { items: vec![1] }).map_or(0, |c| c.items.len());
  assert_eq!(owned_or, 1);
  let owned_or_else: usize =
    Some(CustomSeq { items: vec![1, 2] }).map_or_else(|| 0, |c| c.items.len());
  assert_eq!(owned_or_else, 2);

  let mut to_take: Option<CustomSeq> = Some(CustomSeq { items: vec![7] });
  let taken: Option<CustomSeq> = to_take.take();
  assert_eq!(taken, Some(CustomSeq { items: vec![7] }));
  assert!(to_take.is_none());
}

#[test]
fn generic_callers_work_for_bare_and_optional_custom_collections() {
  let mut bare_seq = CustomSeq::default();
  assert_eq!(seq_roundtrip(&mut bare_seq), (2, Some(10), Some(15)));

  let mut opt_seq: Option<CustomSeq> = None;
  assert_eq!(Sequence::remaining_capacity(&opt_seq), Some(16));
  assert_eq!(seq_roundtrip(&mut opt_seq), (2, Some(10), Some(15)));
  assert_eq!(opt_seq.or_empty(), &[5]);
  opt_seq.map_each(|x| *x += 1);
  assert_eq!(opt_seq.or_empty(), &[6]);
  assert!(!opt_seq.is_none_or_empty());
  opt_seq.set_none();
  assert!(opt_seq.is_none_or_empty());

  let mut bare_map = CustomMap::default();
  assert_eq!(map_roundtrip(&mut bare_map), (1, Some(10)));

  let mut opt_map: Option<CustomMap> = None;
  assert_eq!(map_roundtrip(&mut opt_map), (1, Some(10)));
  opt_map.map_each(|_, v| *v *= 2);
  assert_eq!(MapLookup::get(&opt_map, &1), Some(&20));
  opt_map.set_none();
  assert!(opt_map.is_none_or_empty());

  let mut bare_set = CustomSet::default();
  assert_eq!(set_roundtrip(&mut bare_set), (1, true));

  let mut opt_set: Option<CustomSet> = None;
  assert_eq!(set_roundtrip(&mut opt_set), (1, true));
  assert_eq!(OptionalSet::as_deref(&opt_set).map(Set::len), Some(1));
  opt_set.set_none();
  assert!(opt_set.is_none_or_empty());

  // `OptionalSequence` works without `Default`.
  let mut nd: Option<NonDefaultSeq> = None;
  assert!(nd.or_empty().is_empty());
  nd.or_insert_with(|| NonDefaultSeq(vec![4, 5]));
  let doubled: Option<Vec<u8>> = nd.map_into(|x| *x * 2);
  assert_eq!(doubled, Some(vec![8, 10]));
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[test]
fn alloc_collections_optional_resolution() {
  use std::collections::{BTreeMap, BTreeSet};

  let mut vec: Vec<u8> = Vec::new();
  assert_eq!(seq_roundtrip(&mut vec), (2, Some(10), None));
  let mut opt_vec: Option<Vec<u8>> = None;
  assert_eq!(seq_roundtrip(&mut opt_vec), (2, Some(10), None));
  let mapped: Option<Vec<u16>> = opt_vec.map_into(|x| u16::from(*x));
  assert_eq!(mapped, Some(vec![5]));

  let mut map: BTreeMap<u8, u8> = BTreeMap::new();
  assert_eq!(map_roundtrip(&mut map), (1, Some(10)));
  let mut opt_map: Option<BTreeMap<u8, u8>> = None;
  assert_eq!(map_roundtrip(&mut opt_map), (1, Some(10)));
  let pairs: Option<Vec<(u8, u8)>> = opt_map.map_into(|k, v| (*k, *v));
  assert_eq!(pairs, Some(vec![(1, 10)]));

  let mut set: BTreeSet<u8> = BTreeSet::new();
  assert_eq!(set_roundtrip(&mut set), (1, true));
  let mut opt_set: Option<BTreeSet<u8>> = None;
  assert_eq!(set_roundtrip(&mut opt_set), (1, true));
  let members: Option<Vec<u8>> = opt_set.map_into(|m| *m);
  assert_eq!(members, Some(vec![7]));
}

#[cfg(feature = "std")]
#[test]
fn std_hash_collections_optional_resolution() {
  use std::collections::{HashMap, HashSet};

  let mut opt_map: Option<HashMap<u8, u8>> = None;
  assert_eq!(map_roundtrip(&mut opt_map), (1, Some(10)));
  assert!(!opt_map.is_none_or_empty());

  let mut opt_set: Option<HashSet<u8>> = None;
  assert_eq!(set_roundtrip(&mut opt_set), (1, true));
  assert!(!opt_set.is_none_or_empty());
}

#[cfg(feature = "smallvec_1")]
#[test]
fn smallvec_optional_resolution() {
  let mut opt: Option<smallvec_1::SmallVec<[u8; 4]>> = None;
  assert_eq!(seq_roundtrip(&mut opt), (2, Some(10), None));
  assert_eq!(opt.or_empty(), &[5]);
}

#[cfg(feature = "arrayvec_0_7")]
#[test]
fn arrayvec_optional_resolution() {
  let mut opt: Option<arrayvec_0_7::ArrayVec<u8, 8>> = None;
  assert_eq!(Sequence::remaining_capacity(&opt), Some(8));
  assert_eq!(seq_roundtrip(&mut opt), (2, Some(10), Some(7)));
  assert_eq!(opt.or_empty(), &[5]);
}

#[cfg(feature = "indexmap_2")]
#[test]
fn indexmap_optional_resolution() {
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

  let mut opt_map: Option<indexmap_2::IndexMap<u8, u8, State>> = None;
  assert_eq!(map_roundtrip(&mut opt_map), (1, Some(10)));
  assert!(!opt_map.is_none_or_empty());

  let mut opt_set: Option<indexmap_2::IndexSet<u8, State>> = None;
  assert_eq!(set_roundtrip(&mut opt_set), (1, true));
  assert!(!opt_set.is_none_or_empty());
}
