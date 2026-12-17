// One module for each impl, and in it one test for each method of the two traits. A test calls a
// method as `<Members as Set>::method`, never `set.method(..)`: the method syntax would take the
// inherent method of the type, and a trait method that only calls itself would pass. The results
// are read back through the type's inherent methods, `Members::contains(&set, &1)`.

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
        assert!(Members::contains(&set, &1));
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
        assert!(Members::contains(&set, &2) && Members::contains(&set, &4));
        assert!(!Members::contains(&set, &1));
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
        assert!(Members::contains(&set, &3));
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
        assert!(Members::contains(&set, &2));
      }

      #[test]
      fn the_member_alias() {
        let member: Member<Members> = 7;
        let mut set = make(&[]);
        <Members as Set>::insert(&mut set, member);
        assert!(Members::contains(&set, &7));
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
}
