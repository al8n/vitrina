// One module for each impl, and in it one test for each method of the two traits. A test calls a
// method as `<Map as Mapping>::method`, never `map.method(..)`: the method syntax would take the
// inherent method of the type, and a trait method that only calls itself would pass. The results
// are read back through the type's inherent methods, as `value_under` does.

// The macros are unused in a build with no map type.
#[allow(unused_macros)]
macro_rules! mapping_tests {
  ($name:ident, $map:ty) => {
    mod $name {
      use crate::{Key, MapLookup, Mapping, Value};

      type Map = $map;

      fn make(entries: &[(u8, u8)]) -> Map {
        entries.iter().copied().collect()
      }

      // The value under `key`, through the map's inherent `get`.
      fn value_under(map: &Map, key: u8) -> Option<u8> {
        Map::get(map, &key).copied()
      }

      #[test]
      fn len() {
        assert_eq!(<Map as Mapping>::len(&make(&[(1, 10), (2, 20)])), 2);
        assert_eq!(<Map as Mapping>::len(&make(&[])), 0);
      }

      #[test]
      fn is_empty() {
        assert!(<Map as Mapping>::is_empty(&make(&[])));
        assert!(!<Map as Mapping>::is_empty(&make(&[(1, 10)])));
      }

      #[test]
      fn insert() {
        let mut map = make(&[]);
        assert_eq!(<Map as Mapping>::insert(&mut map, 1, 10), None);
        assert_eq!(<Map as Mapping>::insert(&mut map, 2, 20), None);
        assert_eq!(<Map as Mapping>::insert(&mut map, 1, 11), Some(10));
        assert_eq!(Map::len(&map), 2);
        assert_eq!(value_under(&map, 1), Some(11));
      }

      #[test]
      fn retain() {
        let mut map = make(&[(1, 10), (2, 20), (3, 30), (4, 40)]);
        let mut seen = 0;
        <Map as Mapping>::retain(&mut map, |key, value| {
          seen += 1;
          *value += 1;
          key % 2 == 0
        });
        assert_eq!(seen, 4);
        assert_eq!(Map::len(&map), 2);
        assert_eq!(value_under(&map, 2), Some(21));
        assert_eq!(value_under(&map, 4), Some(41));
        assert_eq!(value_under(&map, 1), None);
      }

      #[test]
      fn clear() {
        let mut map = make(&[(1, 10), (2, 20)]);
        <Map as Mapping>::clear(&mut map);
        assert!(Map::is_empty(&map));
      }

      #[test]
      fn extend_from() {
        let mut map = make(&[(1, 10)]);
        <Map as Mapping>::extend_from(&mut map, [(2, 20), (1, 11)]);
        <Map as Mapping>::extend_from(&mut map, core::iter::empty());
        assert_eq!(Map::len(&map), 2);
        assert_eq!(value_under(&map, 1), Some(11));
        assert_eq!(value_under(&map, 2), Some(20));
      }

      #[test]
      fn get() {
        let map = make(&[(1, 10)]);
        assert_eq!(<Map as MapLookup<u8>>::get(&map, &1), Some(&10));
        assert_eq!(<Map as MapLookup<u8>>::get(&map, &2), None);
      }

      #[test]
      fn get_mut() {
        let mut map = make(&[(1, 10)]);
        *<Map as MapLookup<u8>>::get_mut(&mut map, &1).unwrap() += 5;
        assert_eq!(<Map as MapLookup<u8>>::get_mut(&mut map, &2), None);
        assert_eq!(value_under(&map, 1), Some(15));
      }

      #[test]
      fn contains_key() {
        let map = make(&[(1, 10)]);
        assert!(<Map as MapLookup<u8>>::contains_key(&map, &1));
        assert!(!<Map as MapLookup<u8>>::contains_key(&map, &2));
      }

      #[test]
      fn remove() {
        let mut map = make(&[(1, 10), (2, 20)]);
        assert_eq!(<Map as MapLookup<u8>>::remove(&mut map, &1), Some(10));
        assert_eq!(<Map as MapLookup<u8>>::remove(&mut map, &1), None);
        assert_eq!(Map::len(&map), 1);
        assert_eq!(value_under(&map, 2), Some(20));
      }

      #[test]
      fn the_key_and_value_aliases() {
        let key: Key<Map> = 1;
        let value: Value<Map> = 10;
        let mut map = make(&[]);
        <Map as Mapping>::insert(&mut map, key, value);
        assert_eq!(value_under(&map, 1), Some(10));
      }
    }
  };
}

// A `String` key is searched by a `&str` as by a `&String`.
#[allow(unused_macros)]
macro_rules! borrowed_lookup_tests {
  ($name:ident, $map:ty) => {
    mod $name {
      use std::string::{String, ToString};

      use crate::{MapLookup, Mapping};

      type Map = $map;

      #[test]
      fn a_string_key_is_searched_by_a_str() {
        let mut map = Map::default();
        <Map as Mapping>::insert(&mut map, "a".to_string(), 1);
        assert_eq!(<Map as MapLookup<str>>::get(&map, "a"), Some(&1));
        assert_eq!(
          <Map as MapLookup<String>>::get(&map, &"a".to_string()),
          Some(&1)
        );
        *<Map as MapLookup<str>>::get_mut(&mut map, "a").unwrap() += 1;
        assert!(<Map as MapLookup<str>>::contains_key(&map, "a"));
        assert!(!<Map as MapLookup<str>>::contains_key(&map, "b"));
        assert_eq!(<Map as MapLookup<str>>::remove(&mut map, "a"), Some(2));
        assert!(<Map as Mapping>::is_empty(&map));
      }
    }
  };
}

#[cfg(feature = "std")]
mapping_tests!(hash_map, std::collections::HashMap<u8, u8>);

#[cfg(feature = "std")]
borrowed_lookup_tests!(
  hash_map_by_str,
  std::collections::HashMap<std::string::String, u8>
);

#[cfg(any(feature = "std", feature = "alloc"))]
mapping_tests!(btree_map, std::collections::BTreeMap<u8, u8>);

#[cfg(any(feature = "std", feature = "alloc"))]
borrowed_lookup_tests!(
  btree_map_by_str,
  std::collections::BTreeMap<std::string::String, u8>
);

#[cfg(feature = "indexmap_2")]
mapping_tests!(
  index_map,
  indexmap_2::IndexMap<u8, u8, crate::test_hasher::State>
);

#[cfg(all(feature = "indexmap_2", any(feature = "std", feature = "alloc")))]
borrowed_lookup_tests!(
  index_map_by_str,
  indexmap_2::IndexMap<std::string::String, u8, crate::test_hasher::State>
);

#[allow(unused_macros)]
macro_rules! hash_reserve_tests {
  ($name:ident, $map:ty) => {
    mod $name {
      use crate::Mapping;

      type Map = $map;

      #[test]
      fn reserve_grows_capacity() {
        let mut map = Map::default();
        assert_eq!(Map::capacity(&map), 0);
        <Map as Mapping>::reserve(&mut map, 0);
        assert_eq!(Map::capacity(&map), 0);
        <Map as Mapping>::reserve(&mut map, 32);
        assert!(Map::capacity(&map) >= 32);
        <Map as Mapping>::insert(&mut map, 1, 10);
        <Map as Mapping>::insert(&mut map, 2, 20);
        <Map as Mapping>::reserve(&mut map, 64);
        assert!(Map::capacity(&map) >= 66);
        assert_eq!(Map::get(&map, &1), Some(&10));
        assert_eq!(Map::get(&map, &2), Some(&20));
      }
    }
  };
}

#[cfg(feature = "std")]
hash_reserve_tests!(hash_map_reserve, std::collections::HashMap<u8, u8>);

#[cfg(feature = "indexmap_2")]
hash_reserve_tests!(
  index_map_reserve,
  indexmap_2::IndexMap<u8, u8, crate::test_hasher::State>
);

#[cfg(any(feature = "std", feature = "alloc"))]
#[test]
fn btree_map_reserve_is_a_no_op() {
  use std::collections::BTreeMap;

  use crate::Mapping;

  let mut map = BTreeMap::<u8, u8>::new();
  <BTreeMap<u8, u8> as Mapping>::reserve(&mut map, 100);
  <BTreeMap<u8, u8> as Mapping>::reserve(&mut map, usize::MAX);
  assert!(map.is_empty());
  map.insert(1, 10);
  <BTreeMap<u8, u8> as Mapping>::reserve(&mut map, usize::MAX);
  assert_eq!(map.get(&1), Some(&10));
}

// `remove` is `shift_remove`, and the rest keep their order. `swap_remove`, one call away on the
// map itself, moves the last entry into the gap.
#[cfg(feature = "indexmap_2")]
mod index_map_order {
  use indexmap_2::IndexMap;

  use crate::{MapLookup, Mapping, test_hasher::State};

  type Map = IndexMap<u32, u32, State>;

  fn five() -> Map {
    (0..5).map(|i| (i, i)).collect()
  }

  #[test]
  fn remove_keeps_the_order_of_the_rest() {
    let mut map = five();
    assert_eq!(<Map as MapLookup<u32>>::remove(&mut map, &1), Some(1));
    assert!(Map::keys(&map).copied().eq([0, 2, 3, 4]));

    let mut swapped = five();
    assert_eq!(Map::swap_remove(&mut swapped, &1), Some(1));
    assert!(Map::keys(&swapped).copied().eq([0, 4, 2, 3]));
  }

  #[test]
  fn insert_and_retain_keep_the_order() {
    let mut map = five();
    assert_eq!(<Map as Mapping>::insert(&mut map, 2, 20), Some(2));
    assert_eq!(<Map as Mapping>::insert(&mut map, 5, 5), None);
    <Map as Mapping>::retain(&mut map, |key, _| key % 2 == 0);
    assert!(Map::iter(&map).eq([(&0, &0), (&2, &20), (&4, &4)]));
  }
}

// A type that writes only the required methods keeps the provided `is_empty` and `extend_from`,
// which go through `len` and `insert`.
#[cfg(any(feature = "std", feature = "alloc"))]
mod provided {
  use std::vec::Vec;

  use crate::Mapping;

  struct Pairs {
    entries: Vec<(u8, u8)>,
    inserts: usize,
  }

  impl Mapping for Pairs {
    type Key = u8;
    type Value = u8;

    fn len(&self) -> usize {
      self.entries.len()
    }

    fn insert(&mut self, key: u8, value: u8) -> Option<u8> {
      self.inserts += 1;
      match self.entries.iter_mut().find(|(k, _)| *k == key) {
        Some((_, old)) => Some(core::mem::replace(old, value)),
        None => {
          self.entries.push((key, value));
          None
        }
      }
    }

    fn retain<P: FnMut(&u8, &mut u8) -> bool>(&mut self, mut pred: P) {
      self
        .entries
        .retain_mut(|entry| pred(&entry.0, &mut entry.1));
    }

    fn clear(&mut self) {
      self.entries.clear();
    }
  }

  #[test]
  fn is_empty_reads_len_and_extend_from_inserts_each_entry() {
    let mut map = Pairs {
      entries: Vec::new(),
      inserts: 0,
    };
    assert!(<Pairs as Mapping>::is_empty(&map));
    <Pairs as Mapping>::extend_from(&mut map, [(1, 10), (2, 20), (1, 11)]);
    assert_eq!(map.inserts, 3);
    assert_eq!(map.entries, [(1, 11), (2, 20)]);
    assert!(!<Pairs as Mapping>::is_empty(&map));
    <Pairs as Mapping>::retain(&mut map, |key, _| *key == 2);
    assert_eq!(map.entries, [(2, 20)]);
    <Pairs as Mapping>::clear(&mut map);
    assert!(<Pairs as Mapping>::is_empty(&map));
  }

  #[test]
  fn reserve_defaults_to_a_no_op() {
    let mut map = Pairs {
      entries: Vec::new(),
      inserts: 0,
    };
    <Pairs as Mapping>::reserve(&mut map, 100);
    <Pairs as Mapping>::reserve(&mut map, usize::MAX);
    assert_eq!(map.entries.capacity(), 0);
    assert_eq!(map.inserts, 0);
  }
}

#[allow(unused_macros)]
macro_rules! optional_mapping_tests {
  ($name:ident, $map:ty) => {
    mod $name {
      use crate::{Key, MapLookup, Mapping, OptionalMapping, Value};

      type Inner = $map;
      type Opt = Option<Inner>;

      fn make(entries: &[(u8, u8)]) -> Inner {
        entries.iter().copied().collect()
      }

      #[test]
      fn mapping_reads_distinguish_none_empty_and_non_empty() {
        let none: Opt = None;
        let empty: Opt = Some(make(&[]));
        let full: Opt = Some(make(&[(1, 10), (2, 20)]));

        assert_eq!(<Opt as Mapping>::len(&none), 0);
        assert!(<Opt as Mapping>::is_empty(&none));
        assert_eq!(<Opt as MapLookup<u8>>::get(&none, &1), None);
        assert!(!<Opt as MapLookup<u8>>::contains_key(&none, &1));

        assert_eq!(<Opt as Mapping>::len(&empty), 0);
        assert!(<Opt as Mapping>::is_empty(&empty));
        assert_eq!(<Opt as MapLookup<u8>>::get(&empty, &1), None);
        assert!(!<Opt as MapLookup<u8>>::contains_key(&empty, &1));

        assert_eq!(<Opt as Mapping>::len(&full), 2);
        assert!(!<Opt as Mapping>::is_empty(&full));
        assert_eq!(<Opt as MapLookup<u8>>::get(&full, &1), Some(&10));
        assert!(<Opt as MapLookup<u8>>::contains_key(&full, &2));
      }

      #[test]
      fn mapping_writes_that_add_create_collection() {
        let mut none: Opt = None;
        let k: Key<Opt> = 1;
        let v: Value<Opt> = 10;
        assert_eq!(<Opt as Mapping>::insert(&mut none, k, v), None);
        assert!(none.is_some());
        assert_eq!(<Opt as MapLookup<u8>>::get(&none, &1), Some(&10));
        assert_eq!(<Opt as Mapping>::insert(&mut none, 1, 11), Some(10));
        assert_eq!(<Opt as MapLookup<u8>>::get(&none, &1), Some(&11));

        let mut none_extend: Opt = None;
        <Opt as Mapping>::extend_from(&mut none_extend, [(2, 20), (3, 30)]);
        assert_eq!(<Opt as Mapping>::len(&none_extend), 2);

        let mut none_extend_empty: Opt = None;
        <Opt as Mapping>::extend_from(&mut none_extend_empty, core::iter::empty::<(u8, u8)>());
        assert!(none_extend_empty.is_some());
        assert!(<Opt as Mapping>::is_empty(&none_extend_empty));
      }

      #[test]
      fn mapping_in_place_edits_and_clear_preserve_state() {
        let mut none: Opt = None;
        assert_eq!(<Opt as MapLookup<u8>>::get_mut(&mut none, &1), None);
        assert_eq!(<Opt as MapLookup<u8>>::remove(&mut none, &1), None);
        let mut called = false;
        <Opt as Mapping>::retain(&mut none, |_, _| {
          called = true;
          true
        });
        assert!(!called);
        <Opt as Mapping>::clear(&mut none);
        <Opt as Mapping>::reserve(&mut none, 16);
        assert!(none.is_none());

        let mut empty: Opt = Some(make(&[]));
        assert_eq!(<Opt as MapLookup<u8>>::get_mut(&mut empty, &1), None);
        assert_eq!(<Opt as MapLookup<u8>>::remove(&mut empty, &1), None);
        <Opt as Mapping>::retain(&mut empty, |_, _| true);
        <Opt as Mapping>::clear(&mut empty);
        assert!(empty.is_some());
        assert!(empty.as_ref().unwrap().is_empty());

        let mut full: Opt = Some(make(&[(1, 10), (2, 20), (3, 30)]));
        *<Opt as MapLookup<u8>>::get_mut(&mut full, &1).unwrap() += 5;
        assert_eq!(<Opt as MapLookup<u8>>::remove(&mut full, &2), Some(20));
        <Opt as Mapping>::retain(&mut full, |k, _| *k == 1);
        assert_eq!(<Opt as Mapping>::len(&full), 1);
        assert_eq!(<Opt as MapLookup<u8>>::get(&full, &1), Some(&15));
        <Opt as Mapping>::clear(&mut full);
        assert!(full.is_some());
        assert!(full.as_ref().unwrap().is_empty());
      }

      #[test]
      fn optional_mapping_combinators_transforms_and_accessors() {
        let none: Opt = None;
        let empty: Opt = Some(make(&[]));
        let full: Opt = Some(make(&[(1, 10), (2, 20)]));

        assert_eq!(<Opt as OptionalMapping>::map(&none, Inner::len), None);
        assert_eq!(<Opt as OptionalMapping>::map(&empty, Inner::len), Some(0));
        assert_eq!(<Opt as OptionalMapping>::map(&full, Inner::len), Some(2));

        assert_eq!(<Opt as OptionalMapping>::map_or(&none, 99, Inner::len), 99);
        assert_eq!(<Opt as OptionalMapping>::map_or(&empty, 99, Inner::len), 0);
        assert_eq!(<Opt as OptionalMapping>::map_or(&full, 99, Inner::len), 2);

        assert_eq!(
          <Opt as OptionalMapping>::map_or_else(&none, || 88, Inner::len),
          88
        );
        assert_eq!(
          <Opt as OptionalMapping>::map_or_else(&empty, || 88, Inner::len),
          0
        );
        assert_eq!(
          <Opt as OptionalMapping>::map_or_else(&full, || 88, Inner::len),
          2
        );

        assert!(!<Opt as OptionalMapping>::is_some_and(
          &none,
          Inner::is_empty
        ));
        assert!(<Opt as OptionalMapping>::is_some_and(
          &empty,
          Inner::is_empty
        ));
        assert!(!<Opt as OptionalMapping>::is_some_and(
          &full,
          Inner::is_empty
        ));

        assert!(<Opt as OptionalMapping>::is_none_or(&none, Inner::is_empty));
        assert!(<Opt as OptionalMapping>::is_none_or(
          &empty,
          Inner::is_empty
        ));
        assert!(!<Opt as OptionalMapping>::is_none_or(
          &full,
          Inner::is_empty
        ));

        assert!(<Opt as OptionalMapping>::is_none_or_empty(&none));
        assert!(<Opt as OptionalMapping>::is_none_or_empty(&empty));
        assert!(!<Opt as OptionalMapping>::is_none_or_empty(&full));

        assert!(<Opt as OptionalMapping>::as_deref(&none).is_none());
        assert_eq!(
          <Opt as OptionalMapping>::as_deref(&empty).map(Inner::len),
          Some(0)
        );
        assert_eq!(
          <Opt as OptionalMapping>::as_deref(&full).map(Inner::len),
          Some(2)
        );

        let out_none: Option<Inner> =
          <Opt as OptionalMapping>::map_into(&none, |k, v| (*k, *v * 2));
        let out_empty: Option<Inner> =
          <Opt as OptionalMapping>::map_into(&empty, |k, v| (*k, *v * 2));
        let out_full: Option<Inner> =
          <Opt as OptionalMapping>::map_into(&full, |k, v| (*k, *v * 2));
        assert!(out_none.is_none());
        assert!(out_empty.as_ref().is_some_and(Inner::is_empty));
        assert_eq!(out_full.as_ref().and_then(|m| Inner::get(m, &1)), Some(&20));
        assert_eq!(out_full.as_ref().and_then(|m| Inner::get(m, &2)), Some(&40));

        let mut mut_none: Opt = None;
        assert_eq!(
          <Opt as OptionalMapping>::map_mut(&mut mut_none, |m| m.len()),
          None
        );
        <Opt as OptionalMapping>::map_each(&mut mut_none, |_, v| *v += 1);
        assert!(<Opt as OptionalMapping>::as_deref_mut(&mut mut_none).is_none());
        assert!(mut_none.is_none());

        let mut mut_full: Opt = Some(make(&[(1, 10), (2, 20)]));
        <Opt as OptionalMapping>::map_each(&mut mut_full, |k, v| *v += *k);
        assert_eq!(<Opt as MapLookup<u8>>::get(&mut_full, &1), Some(&11));
        assert_eq!(<Opt as MapLookup<u8>>::get(&mut_full, &2), Some(&22));
        assert_eq!(
          <Opt as OptionalMapping>::map_mut(&mut mut_full, |m| Inner::insert(m, 3, 30)),
          Some(None)
        );
        assert_eq!(
          <Opt as OptionalMapping>::as_deref_mut(&mut mut_full)
            .and_then(|m| Inner::get_mut(m, &3))
            .copied(),
          Some(30)
        );

        let mut inserted: Opt = None;
        <Opt as OptionalMapping>::or_insert_default(&mut inserted).insert(9, 90);
        assert_eq!(<Opt as MapLookup<u8>>::get(&inserted, &9), Some(&90));

        let mut lazy: Opt = None;
        let mut calls = 0usize;
        <Opt as OptionalMapping>::or_insert_with(&mut lazy, || {
          calls += 1;
          make(&[(4, 40)])
        });
        <Opt as OptionalMapping>::or_insert_with(&mut lazy, || {
          calls += 1;
          make(&[(5, 50)])
        });
        assert_eq!(calls, 1);
        assert_eq!(<Opt as MapLookup<u8>>::get(&lazy, &4), Some(&40));

        let old = <Opt as OptionalMapping>::replace(&mut lazy, make(&[(7, 70)]));
        assert_eq!(old.as_ref().and_then(|m| Inner::get(m, &4)), Some(&40));
        assert_eq!(<Opt as MapLookup<u8>>::get(&lazy, &7), Some(&70));

        <Opt as OptionalMapping>::set_none(&mut lazy);
        assert!(lazy.is_none());
        assert!(<Opt as OptionalMapping>::replace(&mut lazy, make(&[])).is_none());
        assert!(lazy.is_some());
      }
    }
  };
}

#[cfg(feature = "std")]
optional_mapping_tests!(option_hash_map, std::collections::HashMap<u8, u8>);

#[cfg(any(feature = "std", feature = "alloc"))]
optional_mapping_tests!(option_btree_map, std::collections::BTreeMap<u8, u8>);

#[cfg(feature = "indexmap_2")]
optional_mapping_tests!(
  option_index_map,
  indexmap_2::IndexMap<u8, u8, crate::test_hasher::State>
);
