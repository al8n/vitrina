// One module for each impl, and in it one test for each method of the two traits. A test calls a
// method as `<Members as Set>::method`, never `set.method(..)`: the method syntax would take the
// inherent method of the type, and a trait method that only calls itself would pass. The results
// are read back through the type's inherent methods, as `holds` does.

// The macros are unused in a build with no set type.
#[allow(unused_macros)]
macro_rules! set_tests {
  ($name:ident, $set:ty) => {
    mod $name {
      use crate::{Member, Set, SetLookup};

      type Members = $set;

      fn make(members: &[u8]) -> Members {
        members.iter().copied().collect()
      }

      // Whether the set holds `member`, through the set's inherent `contains`.
      fn holds(set: &Members, member: u8) -> bool {
        Members::contains(set, &member)
      }

      #[test]
      fn len() {
        assert_eq!(<Members as Set>::len(&make(&[1, 2, 3])), 3);
        assert_eq!(<Members as Set>::len(&make(&[])), 0);
      }

      #[test]
      fn is_empty() {
        assert!(<Members as Set>::is_empty(&make(&[])));
        assert!(!<Members as Set>::is_empty(&make(&[1])));
      }

      #[test]
      fn insert() {
        let mut set = make(&[]);
        assert!(<Members as Set>::insert(&mut set, 1));
        assert!(<Members as Set>::insert(&mut set, 2));
        assert!(!<Members as Set>::insert(&mut set, 1));
        assert_eq!(Members::len(&set), 2);
        assert!(holds(&set, 1));
      }

      #[test]
      fn retain() {
        let mut set = make(&[1, 2, 3, 4]);
        let mut seen = 0;
        <Members as Set>::retain(&mut set, |member| {
          seen += 1;
          member % 2 == 0
        });
        assert_eq!(seen, 4);
        assert_eq!(Members::len(&set), 2);
        assert!(holds(&set, 2) && holds(&set, 4));
        assert!(!holds(&set, 1));
      }

      #[test]
      fn clear() {
        let mut set = make(&[1, 2]);
        <Members as Set>::clear(&mut set);
        assert!(Members::is_empty(&set));
      }

      #[test]
      fn extend_from() {
        let mut set = make(&[1]);
        <Members as Set>::extend_from(&mut set, [2, 1, 3]);
        <Members as Set>::extend_from(&mut set, core::iter::empty());
        assert_eq!(Members::len(&set), 3);
        assert!(holds(&set, 3));
      }

      #[test]
      fn contains() {
        let set = make(&[1]);
        assert!(<Members as SetLookup<u8>>::contains(&set, &1));
        assert!(!<Members as SetLookup<u8>>::contains(&set, &2));
      }

      #[test]
      fn remove() {
        let mut set = make(&[1, 2]);
        assert!(<Members as SetLookup<u8>>::remove(&mut set, &1));
        assert!(!<Members as SetLookup<u8>>::remove(&mut set, &1));
        assert_eq!(Members::len(&set), 1);
        assert!(holds(&set, 2));
      }

      #[test]
      fn the_member_alias() {
        let member: Member<Members> = 7;
        let mut set = make(&[]);
        <Members as Set>::insert(&mut set, member);
        assert!(holds(&set, 7));
      }
    }
  };
}

// A `String` member is searched by a `&str` as by a `&String`.
#[allow(unused_macros)]
macro_rules! borrowed_lookup_tests {
  ($name:ident, $set:ty) => {
    mod $name {
      use std::string::{String, ToString};

      use crate::{Set, SetLookup};

      type Members = $set;

      #[test]
      fn a_string_member_is_searched_by_a_str() {
        let mut set = Members::default();
        <Members as Set>::insert(&mut set, "a".to_string());
        assert!(<Members as SetLookup<str>>::contains(&set, "a"));
        assert!(<Members as SetLookup<String>>::contains(
          &set,
          &"a".to_string()
        ));
        assert!(!<Members as SetLookup<str>>::contains(&set, "b"));
        assert!(<Members as SetLookup<str>>::remove(&mut set, "a"));
        assert!(<Members as Set>::is_empty(&set));
      }
    }
  };
}

#[cfg(feature = "std")]
set_tests!(hash_set, std::collections::HashSet<u8>);

#[cfg(feature = "std")]
borrowed_lookup_tests!(
  hash_set_by_str,
  std::collections::HashSet<std::string::String>
);

#[cfg(any(feature = "std", feature = "alloc"))]
set_tests!(btree_set, std::collections::BTreeSet<u8>);

#[cfg(any(feature = "std", feature = "alloc"))]
borrowed_lookup_tests!(
  btree_set_by_str,
  std::collections::BTreeSet<std::string::String>
);

#[cfg(feature = "indexmap_2")]
set_tests!(
  index_set,
  indexmap_2::IndexSet<u8, crate::test_hasher::State>
);

#[cfg(all(feature = "indexmap_2", any(feature = "std", feature = "alloc")))]
borrowed_lookup_tests!(
  index_set_by_str,
  indexmap_2::IndexSet<std::string::String, crate::test_hasher::State>
);

#[allow(unused_macros)]
macro_rules! hash_reserve_tests {
  ($name:ident, $set:ty) => {
    mod $name {
      use crate::Set;

      type Members = $set;

      #[test]
      fn reserve_grows_capacity() {
        let mut set = Members::default();
        assert_eq!(Members::capacity(&set), 0);
        <Members as Set>::reserve(&mut set, 0);
        assert_eq!(Members::capacity(&set), 0);
        <Members as Set>::reserve(&mut set, 32);
        assert!(Members::capacity(&set) >= 32);
        <Members as Set>::insert(&mut set, 1);
        <Members as Set>::insert(&mut set, 2);
        <Members as Set>::reserve(&mut set, 64);
        assert!(Members::capacity(&set) >= 66);
        assert!(Members::contains(&set, &1));
        assert!(Members::contains(&set, &2));
      }
    }
  };
}

#[cfg(feature = "std")]
hash_reserve_tests!(hash_set_reserve, std::collections::HashSet<u8>);

#[cfg(feature = "indexmap_2")]
hash_reserve_tests!(
  index_set_reserve,
  indexmap_2::IndexSet<u8, crate::test_hasher::State>
);

#[cfg(any(feature = "std", feature = "alloc"))]
#[test]
fn btree_set_reserve_is_a_no_op() {
  use std::collections::BTreeSet;

  use crate::Set;

  let mut set = BTreeSet::<u8>::new();
  <BTreeSet<u8> as Set>::reserve(&mut set, 100);
  <BTreeSet<u8> as Set>::reserve(&mut set, usize::MAX);
  assert!(set.is_empty());
  set.insert(1);
  <BTreeSet<u8> as Set>::reserve(&mut set, usize::MAX);
  assert!(set.contains(&1));
}

// `remove` is `shift_remove`, and the rest keep their order. `swap_remove`, one call away on the
// set itself, moves the last member into the gap.
#[cfg(feature = "indexmap_2")]
mod index_set_order {
  use indexmap_2::IndexSet;

  use crate::{Set, SetLookup, test_hasher::State};

  type Members = IndexSet<u32, State>;

  fn five() -> Members {
    (0..5).collect()
  }

  #[test]
  fn remove_keeps_the_order_of_the_rest() {
    let mut set = five();
    assert!(<Members as SetLookup<u32>>::remove(&mut set, &1));
    assert!(Members::iter(&set).copied().eq([0, 2, 3, 4]));

    let mut swapped = five();
    assert!(Members::swap_remove(&mut swapped, &1));
    assert!(Members::iter(&swapped).copied().eq([0, 4, 2, 3]));
  }

  #[test]
  fn insert_and_retain_keep_the_order() {
    let mut set = five();
    assert!(!<Members as Set>::insert(&mut set, 2));
    assert!(<Members as Set>::insert(&mut set, 5));
    <Members as Set>::retain(&mut set, |member| member % 2 == 0);
    assert!(Members::iter(&set).copied().eq([0, 2, 4]));
  }
}

// A type that writes only the required methods keeps the provided `is_empty` and `extend_from`,
// which go through `len` and `insert`.
#[cfg(any(feature = "std", feature = "alloc"))]
mod provided {
  use std::vec::Vec;

  use crate::Set;

  struct Distinct {
    members: Vec<u8>,
    inserts: usize,
  }

  impl Set for Distinct {
    type Member = u8;

    fn len(&self) -> usize {
      self.members.len()
    }

    fn insert(&mut self, member: u8) -> bool {
      self.inserts += 1;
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

  #[test]
  fn is_empty_reads_len_and_extend_from_inserts_each_member() {
    let mut set = Distinct {
      members: Vec::new(),
      inserts: 0,
    };
    assert!(<Distinct as Set>::is_empty(&set));
    <Distinct as Set>::extend_from(&mut set, [1, 2, 1]);
    assert_eq!(set.inserts, 3);
    assert_eq!(set.members, [1, 2]);
    assert!(!<Distinct as Set>::is_empty(&set));
    <Distinct as Set>::retain(&mut set, |member| *member == 2);
    assert_eq!(set.members, [2]);
    <Distinct as Set>::clear(&mut set);
    assert!(<Distinct as Set>::is_empty(&set));
  }

  #[test]
  fn reserve_defaults_to_a_no_op() {
    let mut set = Distinct {
      members: Vec::new(),
      inserts: 0,
    };
    <Distinct as Set>::reserve(&mut set, 100);
    <Distinct as Set>::reserve(&mut set, usize::MAX);
    assert_eq!(set.members.capacity(), 0);
    assert_eq!(set.inserts, 0);
  }
}

#[allow(unused_macros)]
macro_rules! optional_set_tests {
  ($name:ident, $set:ty) => {
    mod $name {
      use crate::{Member, OptionalSet, Set, SetLookup};

      type Inner = $set;
      type Opt = Option<Inner>;

      fn make(members: &[u8]) -> Inner {
        members.iter().copied().collect()
      }

      #[test]
      fn set_reads_distinguish_none_empty_and_non_empty() {
        let none: Opt = None;
        let empty: Opt = Some(make(&[]));
        let full: Opt = Some(make(&[1, 2]));

        assert_eq!(<Opt as Set>::len(&none), 0);
        assert!(<Opt as Set>::is_empty(&none));
        assert!(!<Opt as SetLookup<u8>>::contains(&none, &1));

        assert_eq!(<Opt as Set>::len(&empty), 0);
        assert!(<Opt as Set>::is_empty(&empty));
        assert!(!<Opt as SetLookup<u8>>::contains(&empty, &1));

        assert_eq!(<Opt as Set>::len(&full), 2);
        assert!(!<Opt as Set>::is_empty(&full));
        assert!(<Opt as SetLookup<u8>>::contains(&full, &1));
        assert!(!<Opt as SetLookup<u8>>::contains(&full, &9));
      }

      #[test]
      fn set_writes_that_add_create_collection() {
        let mut none: Opt = None;
        let m: Member<Opt> = 1;
        assert!(<Opt as Set>::insert(&mut none, m));
        assert!(none.is_some());
        assert!(!<Opt as Set>::insert(&mut none, 1));
        assert!(<Opt as SetLookup<u8>>::contains(&none, &1));

        let mut none_extend: Opt = None;
        <Opt as Set>::extend_from(&mut none_extend, [2, 3, 2]);
        assert_eq!(<Opt as Set>::len(&none_extend), 2);

        let mut none_extend_empty: Opt = None;
        <Opt as Set>::extend_from(&mut none_extend_empty, core::iter::empty::<u8>());
        assert!(none_extend_empty.is_some());
        assert!(<Opt as Set>::is_empty(&none_extend_empty));
      }

      #[test]
      fn set_in_place_edits_and_clear_preserve_state() {
        let mut none: Opt = None;
        assert!(!<Opt as SetLookup<u8>>::remove(&mut none, &1));
        let mut called = false;
        <Opt as Set>::retain(&mut none, |_| {
          called = true;
          true
        });
        assert!(!called);
        <Opt as Set>::clear(&mut none);
        <Opt as Set>::reserve(&mut none, 16);
        assert!(none.is_none());

        let mut empty: Opt = Some(make(&[]));
        assert!(!<Opt as SetLookup<u8>>::remove(&mut empty, &1));
        <Opt as Set>::retain(&mut empty, |_| true);
        <Opt as Set>::clear(&mut empty);
        assert!(empty.is_some());
        assert!(empty.as_ref().unwrap().is_empty());

        let mut full: Opt = Some(make(&[1, 2, 3]));
        assert!(<Opt as SetLookup<u8>>::remove(&mut full, &2));
        assert!(!<Opt as SetLookup<u8>>::remove(&mut full, &2));
        <Opt as Set>::retain(&mut full, |x| *x == 1);
        assert_eq!(<Opt as Set>::len(&full), 1);
        <Opt as Set>::clear(&mut full);
        assert!(full.is_some());
        assert!(full.as_ref().unwrap().is_empty());
      }

      #[test]
      fn optional_set_combinators_transforms_and_accessors() {
        let none: Opt = None;
        let empty: Opt = Some(make(&[]));
        let full: Opt = Some(make(&[1, 2]));

        assert_eq!(<Opt as OptionalSet>::map(&none, Inner::len), None);
        assert_eq!(<Opt as OptionalSet>::map(&empty, Inner::len), Some(0));
        assert_eq!(<Opt as OptionalSet>::map(&full, Inner::len), Some(2));

        assert_eq!(<Opt as OptionalSet>::map_or(&none, 99, Inner::len), 99);
        assert_eq!(<Opt as OptionalSet>::map_or(&empty, 99, Inner::len), 0);
        assert_eq!(<Opt as OptionalSet>::map_or(&full, 99, Inner::len), 2);

        assert_eq!(
          <Opt as OptionalSet>::map_or_else(&none, || 88, Inner::len),
          88
        );
        assert_eq!(
          <Opt as OptionalSet>::map_or_else(&empty, || 88, Inner::len),
          0
        );
        assert_eq!(
          <Opt as OptionalSet>::map_or_else(&full, || 88, Inner::len),
          2
        );

        assert!(!<Opt as OptionalSet>::is_some_and(&none, Inner::is_empty));
        assert!(<Opt as OptionalSet>::is_some_and(&empty, Inner::is_empty));
        assert!(!<Opt as OptionalSet>::is_some_and(&full, Inner::is_empty));

        assert!(<Opt as OptionalSet>::is_none_or(&none, Inner::is_empty));
        assert!(<Opt as OptionalSet>::is_none_or(&empty, Inner::is_empty));
        assert!(!<Opt as OptionalSet>::is_none_or(&full, Inner::is_empty));

        assert!(<Opt as OptionalSet>::is_none_or_empty(&none));
        assert!(<Opt as OptionalSet>::is_none_or_empty(&empty));
        assert!(!<Opt as OptionalSet>::is_none_or_empty(&full));

        assert!(<Opt as OptionalSet>::as_deref(&none).is_none());
        assert_eq!(
          <Opt as OptionalSet>::as_deref(&empty).map(Inner::len),
          Some(0)
        );
        assert_eq!(
          <Opt as OptionalSet>::as_deref(&full).map(Inner::len),
          Some(2)
        );

        let out_none: Option<Inner> = <Opt as OptionalSet>::map_into(&none, |m| *m * 10);
        let out_empty: Option<Inner> = <Opt as OptionalSet>::map_into(&empty, |m| *m * 10);
        let out_full: Option<Inner> = <Opt as OptionalSet>::map_into(&full, |m| *m * 10);
        assert!(out_none.is_none());
        assert!(out_empty.as_ref().is_some_and(Inner::is_empty));
        assert!(out_full.as_ref().is_some_and(|s| Inner::contains(s, &10)));
        assert!(out_full.as_ref().is_some_and(|s| Inner::contains(s, &20)));

        let mut mut_none: Opt = None;
        assert_eq!(
          <Opt as OptionalSet>::map_mut(&mut mut_none, |s| s.len()),
          None
        );
        assert!(<Opt as OptionalSet>::as_deref_mut(&mut mut_none).is_none());
        assert!(mut_none.is_none());

        let mut mut_full: Opt = Some(make(&[1]));
        assert_eq!(
          <Opt as OptionalSet>::map_mut(&mut mut_full, |s| Inner::insert(s, 2)),
          Some(true)
        );
        assert!(<Opt as OptionalSet>::as_deref_mut(&mut mut_full).is_some_and(|s| s.len() == 2));

        let mut inserted: Opt = None;
        <Opt as OptionalSet>::or_insert_default(&mut inserted).insert(9);
        assert!(<Opt as SetLookup<u8>>::contains(&inserted, &9));

        let mut lazy: Opt = None;
        let mut calls = 0usize;
        <Opt as OptionalSet>::or_insert_with(&mut lazy, || {
          calls += 1;
          make(&[4])
        });
        <Opt as OptionalSet>::or_insert_with(&mut lazy, || {
          calls += 1;
          make(&[5])
        });
        assert_eq!(calls, 1);
        assert!(<Opt as SetLookup<u8>>::contains(&lazy, &4));

        let old = <Opt as OptionalSet>::replace(&mut lazy, make(&[7]));
        assert!(old.as_ref().is_some_and(|s| Inner::contains(s, &4)));
        assert!(<Opt as SetLookup<u8>>::contains(&lazy, &7));

        <Opt as OptionalSet>::set_none(&mut lazy);
        assert!(lazy.is_none());
        assert!(<Opt as OptionalSet>::replace(&mut lazy, make(&[])).is_none());
        assert!(lazy.is_some());
      }
    }
  };
}

#[cfg(feature = "std")]
optional_set_tests!(option_hash_set, std::collections::HashSet<u8>);

#[cfg(any(feature = "std", feature = "alloc"))]
optional_set_tests!(option_btree_set, std::collections::BTreeSet<u8>);

#[cfg(feature = "indexmap_2")]
optional_set_tests!(
  option_index_set,
  indexmap_2::IndexSet<u8, crate::test_hasher::State>
);
