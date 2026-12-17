// One module for each impl, and in it one test for each method of the two traits. A test calls a
// method as `<Map as Mapping>::method`, never `map.method(..)`: the method syntax would take the
// inherent method of the type, and a trait method that only calls itself would pass. The results
// are read back through the type's inherent methods, `Map::get(&map, &1)`.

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
        assert_eq!(Map::get(&map, &1), Some(&11));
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
        assert_eq!(Map::get(&map, &2), Some(&21));
        assert_eq!(Map::get(&map, &4), Some(&41));
        assert_eq!(Map::get(&map, &1), None);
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
        assert_eq!(Map::get(&map, &1), Some(&11));
        assert_eq!(Map::get(&map, &2), Some(&20));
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
        assert_eq!(Map::get(&map, &1), Some(&15));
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
        assert_eq!(Map::get(&map, &2), Some(&20));
      }

      #[test]
      fn the_key_and_value_aliases() {
        let key: Key<Map> = 1;
        let value: Value<Map> = 10;
        let mut map = make(&[]);
        <Map as Mapping>::insert(&mut map, key, value);
        assert_eq!(Map::get(&map, &1), Some(&10));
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
}
