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
  let mut fallback_runs = 0_usize;
  let owned_or_else: usize = Some(CustomSeq { items: vec![1, 2] }).map_or_else(
    || {
      fallback_runs += 1;
      0
    },
    |c| c.items.len(),
  );
  assert_eq!((owned_or_else, fallback_runs), (2, 0));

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
  assert_eq!(OptionalSequence::or_empty(&opt_seq), &[5]);
  OptionalSequence::map_each(&mut opt_seq, |x| *x += 1);
  assert_eq!(OptionalSequence::or_empty(&opt_seq), &[6]);
  assert!(!OptionalSequence::is_none_or_empty(&opt_seq));
  OptionalSequence::set_none(&mut opt_seq);
  assert!(OptionalSequence::is_none_or_empty(&opt_seq));

  let mut bare_map = CustomMap::default();
  assert_eq!(map_roundtrip(&mut bare_map), (1, Some(10)));

  let mut opt_map: Option<CustomMap> = None;
  assert_eq!(map_roundtrip(&mut opt_map), (1, Some(10)));
  OptionalMapping::map_each(&mut opt_map, |_, v| *v *= 2);
  assert_eq!(MapLookup::get(&opt_map, &1), Some(&20));
  OptionalMapping::set_none(&mut opt_map);
  assert!(OptionalMapping::is_none_or_empty(&opt_map));

  let mut bare_set = CustomSet::default();
  assert_eq!(set_roundtrip(&mut bare_set), (1, true));

  let mut opt_set: Option<CustomSet> = None;
  assert_eq!(set_roundtrip(&mut opt_set), (1, true));
  assert_eq!(OptionalSet::as_deref(&opt_set).map(Set::len), Some(1));
  OptionalSet::set_none(&mut opt_set);
  assert!(OptionalSet::is_none_or_empty(&opt_set));

  // `OptionalSequence` works without `Default`.
  let mut nd: Option<NonDefaultSeq> = None;
  assert!(OptionalSequence::or_empty(&nd).is_empty());
  OptionalSequence::or_insert_with(&mut nd, || NonDefaultSeq(vec![4, 5]));
  let doubled: Option<Vec<u8>> = OptionalSequence::map_into(&nd, |x| *x * 2);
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
  let mapped: Option<Vec<u16>> = OptionalSequence::map_into(&opt_vec, |x| u16::from(*x));
  assert_eq!(mapped, Some(vec![5]));

  let mut map: BTreeMap<u8, u8> = BTreeMap::new();
  assert_eq!(map_roundtrip(&mut map), (1, Some(10)));
  let mut opt_map: Option<BTreeMap<u8, u8>> = None;
  assert_eq!(map_roundtrip(&mut opt_map), (1, Some(10)));
  let pairs: Option<Vec<(u8, u8)>> = OptionalMapping::map_into(&opt_map, |k, v| (*k, *v));
  assert_eq!(pairs, Some(vec![(1, 10)]));

  let mut set: BTreeSet<u8> = BTreeSet::new();
  assert_eq!(set_roundtrip(&mut set), (1, true));
  let mut opt_set: Option<BTreeSet<u8>> = None;
  assert_eq!(set_roundtrip(&mut opt_set), (1, true));
  let members: Option<Vec<u8>> = OptionalSet::map_into(&opt_set, |m| *m);
  assert_eq!(members, Some(vec![7]));
}

#[cfg(feature = "std")]
#[test]
fn std_hash_collections_optional_resolution() {
  use std::collections::{HashMap, HashSet};

  let mut opt_map: Option<HashMap<u8, u8>> = None;
  assert_eq!(map_roundtrip(&mut opt_map), (1, Some(10)));
  assert!(!OptionalMapping::is_none_or_empty(&opt_map));

  let mut opt_set: Option<HashSet<u8>> = None;
  assert_eq!(set_roundtrip(&mut opt_set), (1, true));
  assert!(!OptionalSet::is_none_or_empty(&opt_set));
}

#[cfg(feature = "smallvec_1")]
#[test]
fn smallvec_optional_resolution() {
  let mut opt: Option<smallvec_1::SmallVec<[u8; 4]>> = None;
  assert_eq!(seq_roundtrip(&mut opt), (2, Some(10), None));
  assert_eq!(OptionalSequence::or_empty(&opt), &[5]);
}

#[cfg(feature = "arrayvec_0_7")]
#[test]
fn arrayvec_optional_resolution() {
  let mut opt: Option<arrayvec_0_7::ArrayVec<u8, 8>> = None;
  assert_eq!(Sequence::remaining_capacity(&opt), Some(8));
  assert_eq!(seq_roundtrip(&mut opt), (2, Some(10), Some(7)));
  assert_eq!(OptionalSequence::or_empty(&opt), &[5]);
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
  assert!(!OptionalMapping::is_none_or_empty(&opt_map));

  let mut opt_set: Option<indexmap_2::IndexSet<u8, State>> = None;
  assert_eq!(set_roundtrip(&mut opt_set), (1, true));
  assert!(!OptionalSet::is_none_or_empty(&opt_set));
}

mod wildcard_copy_option_resolution {
  use vitrina::*;

  #[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
  struct CopySeq {
    buf: [u64; 4],
    len: usize,
  }

  impl Sequence for CopySeq {
    type Item = u64;

    fn as_slice(&self) -> &[u64] {
      &self.buf[..self.len]
    }

    fn as_mut_slice(&mut self) -> &mut [u64] {
      &mut self.buf[..self.len]
    }

    fn push(&mut self, item: u64) {
      self.buf[self.len] = item;
      self.len += 1;
    }

    fn insert(&mut self, index: usize, item: u64) {
      assert!(index <= self.len);
      self.buf.copy_within(index..self.len, index + 1);
      self.buf[index] = item;
      self.len += 1;
    }

    fn remove(&mut self, index: usize) -> u64 {
      assert!(index < self.len);
      let out = self.buf[index];
      self.buf.copy_within(index + 1..self.len, index);
      self.len -= 1;
      out
    }

    fn pop(&mut self) -> Option<u64> {
      if self.len == 0 {
        return None;
      }
      self.len -= 1;
      Some(self.buf[self.len])
    }

    fn retain<P: FnMut(&u64) -> bool>(&mut self, mut pred: P) {
      let mut write = 0;
      let mut read = 0;
      while read < self.len {
        if pred(&self.buf[read]) {
          self.buf[write] = self.buf[read];
          write += 1;
        }
        read += 1;
      }
      self.len = write;
    }

    fn truncate(&mut self, len: usize) {
      if len < self.len {
        self.len = len;
      }
    }
  }

  #[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
  struct CopyMap {
    keys: [u64; 4],
    vals: [u64; 4],
    len: usize,
  }

  impl Mapping for CopyMap {
    type Key = u64;
    type Value = u64;

    fn len(&self) -> usize {
      self.len
    }

    fn insert(&mut self, key: u64, value: u64) -> Option<u64> {
      let mut idx = 0;
      while idx < self.len {
        if self.keys[idx] == key {
          return Some(core::mem::replace(&mut self.vals[idx], value));
        }
        idx += 1;
      }
      self.keys[self.len] = key;
      self.vals[self.len] = value;
      self.len += 1;
      None
    }

    fn retain<P: FnMut(&u64, &mut u64) -> bool>(&mut self, mut pred: P) {
      let mut write = 0;
      let mut read = 0;
      while read < self.len {
        let mut val = self.vals[read];
        if pred(&self.keys[read], &mut val) {
          self.keys[write] = self.keys[read];
          self.vals[write] = val;
          write += 1;
        }
        read += 1;
      }
      self.len = write;
    }

    fn clear(&mut self) {
      self.len = 0;
    }
  }

  #[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
  struct CopySet {
    buf: [u64; 4],
    len: usize,
  }

  impl Set for CopySet {
    type Member = u64;

    fn len(&self) -> usize {
      self.len
    }

    fn insert(&mut self, member: u64) -> bool {
      if self.buf[..self.len].contains(&member) {
        return false;
      }
      self.buf[self.len] = member;
      self.len += 1;
      true
    }

    fn retain<P: FnMut(&u64) -> bool>(&mut self, mut pred: P) {
      let mut write = 0;
      let mut read = 0;
      while read < self.len {
        if pred(&self.buf[read]) {
          self.buf[write] = self.buf[read];
          write += 1;
        }
        read += 1;
      }
      self.len = write;
    }

    fn clear(&mut self) {
      self.len = 0;
    }
  }

  #[test]
  fn ref_option_copy_collections_resolve_to_inherent_option_methods() {
    let seq_opt: Option<CopySeq> = Some(CopySeq {
      buf: [1, 0, 0, 0],
      len: 1,
    });
    let seq_ref: &Option<CopySeq> = &seq_opt;
    assert_eq!(
      seq_ref.map(|v| core::mem::size_of_val(&v)),
      Some(core::mem::size_of::<CopySeq>())
    );
    assert_eq!(seq_ref.map(|v: CopySeq| v.len), Some(1));
    assert_eq!(seq_ref.map_or(0, |v: CopySeq| v.len), 1);
    let mut seq_fallback = 0_usize;
    assert_eq!(
      seq_ref.map_or_else(
        || {
          seq_fallback += 1;
          0
        },
        |v: CopySeq| v.len
      ),
      1
    );
    assert_eq!(seq_fallback, 0);
    assert!(seq_ref.is_some_and(|v: CopySeq| v.len == 1));
    assert!(seq_ref.is_none_or(|v: CopySeq| v.len == 1));

    let map_opt: Option<CopyMap> = Some(CopyMap {
      keys: [1, 0, 0, 0],
      vals: [9, 0, 0, 0],
      len: 1,
    });
    let map_ref: &Option<CopyMap> = &map_opt;
    assert_eq!(
      map_ref.map(|v| core::mem::size_of_val(&v)),
      Some(core::mem::size_of::<CopyMap>())
    );
    assert_eq!(map_ref.map(|v: CopyMap| v.len), Some(1));
    assert_eq!(map_ref.map_or(0, |v: CopyMap| v.len), 1);
    let mut map_fallback = 0_usize;
    assert_eq!(
      map_ref.map_or_else(
        || {
          map_fallback += 1;
          0
        },
        |v: CopyMap| v.len
      ),
      1
    );
    assert_eq!(map_fallback, 0);
    assert!(map_ref.is_some_and(|v: CopyMap| v.len == 1));
    assert!(map_ref.is_none_or(|v: CopyMap| v.len == 1));

    let set_opt: Option<CopySet> = Some(CopySet {
      buf: [7, 0, 0, 0],
      len: 1,
    });
    let set_ref: &Option<CopySet> = &set_opt;
    assert_eq!(
      set_ref.map(|v| core::mem::size_of_val(&v)),
      Some(core::mem::size_of::<CopySet>())
    );
    assert_eq!(set_ref.map(|v: CopySet| v.len), Some(1));
    assert_eq!(set_ref.map_or(0, |v: CopySet| v.len), 1);
    let mut set_fallback = 0_usize;
    assert_eq!(
      set_ref.map_or_else(
        || {
          set_fallback += 1;
          0
        },
        |v: CopySet| v.len
      ),
      1
    );
    assert_eq!(set_fallback, 0);
    assert!(set_ref.is_some_and(|v: CopySet| v.len == 1));
    assert!(set_ref.is_none_or(|v: CopySet| v.len == 1));
  }
}
