// One module for each impl, and in it one test for each method of the trait. A test calls a method
// as `<List as Sequence>::method`, never `list.method(..)`: the method syntax would take the
// inherent method of the type, and a trait method that only calls itself would pass.

// The macro is unused in a build with no list type.
#[allow(unused_macros)]
macro_rules! sequence_tests {
  ($name:ident, $list:ty) => {
    mod $name {
      use crate::{Item, Sequence};

      type List = $list;

      fn make(items: &[u8]) -> List {
        items.iter().copied().collect()
      }

      #[test]
      fn as_slice() {
        let list = make(&[1, 2, 3]);
        assert_eq!(<List as Sequence>::as_slice(&list), &[1, 2, 3]);
        assert!(<List as Sequence>::as_slice(&make(&[])).is_empty());
      }

      #[test]
      fn as_mut_slice() {
        let mut list = make(&[1, 2, 3]);
        <List as Sequence>::as_mut_slice(&mut list)[1] = 9;
        assert_eq!(&list[..], &[1, 9, 3]);
      }

      #[test]
      fn push() {
        let mut list = make(&[]);
        <List as Sequence>::push(&mut list, 1);
        <List as Sequence>::push(&mut list, 2);
        assert_eq!(&list[..], &[1, 2]);
      }

      #[test]
      fn insert() {
        let mut list = make(&[2, 4]);
        <List as Sequence>::insert(&mut list, 1, 3);
        <List as Sequence>::insert(&mut list, 0, 1);
        <List as Sequence>::insert(&mut list, 4, 5);
        assert_eq!(&list[..], &[1, 2, 3, 4, 5]);
      }

      #[test]
      #[should_panic]
      fn insert_past_the_end() {
        let mut list = make(&[1]);
        <List as Sequence>::insert(&mut list, 2, 9);
      }

      #[test]
      fn remove() {
        let mut list = make(&[1, 2, 3, 4]);
        assert_eq!(<List as Sequence>::remove(&mut list, 1), 2);
        assert_eq!(<List as Sequence>::remove(&mut list, 2), 4);
        assert_eq!(<List as Sequence>::remove(&mut list, 0), 1);
        assert_eq!(&list[..], &[3]);
      }

      #[test]
      #[should_panic]
      fn remove_past_the_end() {
        let mut list = make(&[1]);
        <List as Sequence>::remove(&mut list, 1);
      }

      #[test]
      fn pop() {
        let mut list = make(&[1, 2]);
        assert_eq!(<List as Sequence>::pop(&mut list), Some(2));
        assert_eq!(<List as Sequence>::pop(&mut list), Some(1));
        assert_eq!(<List as Sequence>::pop(&mut list), None);
        assert!(list.is_empty());
      }

      #[test]
      fn retain() {
        let mut list = make(&[1, 2, 3, 4, 5, 6]);
        let mut seen = [0u8; 6];
        let mut count = 0;
        <List as Sequence>::retain(&mut list, |item| {
          seen[count] = *item;
          count += 1;
          item % 2 == 0
        });
        assert_eq!(&list[..], &[2, 4, 6]);
        assert_eq!(seen, [1, 2, 3, 4, 5, 6]);
      }

      #[test]
      fn truncate() {
        let mut list = make(&[1, 2, 3, 4]);
        <List as Sequence>::truncate(&mut list, 9);
        assert_eq!(&list[..], &[1, 2, 3, 4]);
        <List as Sequence>::truncate(&mut list, 2);
        assert_eq!(&list[..], &[1, 2]);
        <List as Sequence>::truncate(&mut list, 0);
        assert!(list.is_empty());
      }

      #[test]
      fn extend_from() {
        let mut list = make(&[1]);
        <List as Sequence>::extend_from(&mut list, [2u8, 3]);
        let evens = [4u8, 5, 6, 7].into_iter().filter(|n| n % 2 == 0);
        <List as Sequence>::extend_from(&mut list, evens);
        <List as Sequence>::extend_from(&mut list, core::iter::empty());
        assert_eq!(&list[..], &[1, 2, 3, 4, 6]);
      }

      #[test]
      fn the_item_alias() {
        let item: Item<List> = 7;
        let mut list = make(&[]);
        <List as Sequence>::push(&mut list, item);
        assert_eq!(&list[..], &[7]);
      }
    }
  };
}

#[cfg(any(feature = "std", feature = "alloc"))]
sequence_tests!(vec, std::vec::Vec<u8>);

#[cfg(feature = "smallvec_1")]
sequence_tests!(smallvec, smallvec_1::SmallVec<[u8; 4]>);

#[cfg(feature = "arrayvec_0_7")]
sequence_tests!(arrayvec, arrayvec_0_7::ArrayVec<u8, 8>);

#[cfg(any(feature = "std", feature = "alloc"))]
mod vec_reservation {
  use std::vec::Vec;

  use crate::Sequence;

  #[test]
  fn reserve_exact_grows_capacity() {
    let mut list = Vec::<u8>::new();
    assert_eq!(list.capacity(), 0);
    <Vec<u8> as Sequence>::reserve_exact(&mut list, 0);
    assert_eq!(list.capacity(), 0);
    <Vec<u8> as Sequence>::reserve_exact(&mut list, 16);
    assert!(list.capacity() >= 16);
    <Vec<u8> as Sequence>::extend_from(&mut list, [1, 2, 3, 4]);
    <Vec<u8> as Sequence>::reserve_exact(&mut list, 32);
    assert!(list.capacity() >= 36);
    assert_eq!(&list[..], &[1, 2, 3, 4]);
  }

  #[test]
  fn remaining_capacity_is_none() {
    let mut list = Vec::<u8>::new();
    assert_eq!(<Vec<u8> as Sequence>::remaining_capacity(&list), None);
    <Vec<u8> as Sequence>::push(&mut list, 1);
    assert_eq!(<Vec<u8> as Sequence>::remaining_capacity(&list), None);
  }
}

#[cfg(feature = "smallvec_1")]
mod smallvec_reservation {
  use crate::Sequence;

  type List = smallvec_1::SmallVec<[u8; 4]>;

  #[test]
  fn reserve_exact_stays_inline_then_spills() {
    let mut list = List::new();
    assert!(!list.spilled());
    assert_eq!(list.capacity(), 4);
    <List as Sequence>::reserve_exact(&mut list, 4);
    assert!(!list.spilled());
    assert_eq!(list.capacity(), 4);
    <List as Sequence>::reserve_exact(&mut list, 16);
    assert!(list.spilled());
    assert!(list.capacity() >= 16);
    <List as Sequence>::extend_from(&mut list, [1, 2, 3]);
    <List as Sequence>::reserve_exact(&mut list, 32);
    assert!(list.capacity() >= 35);
    assert_eq!(&list[..], &[1, 2, 3]);
  }

  #[test]
  fn remaining_capacity_is_none() {
    let mut list = List::new();
    assert_eq!(<List as Sequence>::remaining_capacity(&list), None);
    <List as Sequence>::push(&mut list, 1);
    assert_eq!(<List as Sequence>::remaining_capacity(&list), None);
    <List as Sequence>::reserve_exact(&mut list, 16);
    assert!(list.spilled());
    assert_eq!(<List as Sequence>::remaining_capacity(&list), None);
  }
}

#[cfg(feature = "arrayvec_0_7")]
mod arrayvec_reservation {
  use arrayvec_0_7::ArrayVec;

  use crate::Sequence;

  type List = ArrayVec<u8, 4>;

  #[test]
  fn remaining_capacity_tracks_len() {
    let mut list = List::new();
    assert_eq!(<List as Sequence>::remaining_capacity(&list), Some(4));
    <List as Sequence>::push(&mut list, 1);
    assert_eq!(<List as Sequence>::remaining_capacity(&list), Some(3));
    <List as Sequence>::extend_from(&mut list, [2, 3, 4]);
    assert_eq!(<List as Sequence>::remaining_capacity(&list), Some(0));
    assert_eq!(<List as Sequence>::pop(&mut list), Some(4));
    assert_eq!(<List as Sequence>::remaining_capacity(&list), Some(1));
    <List as Sequence>::truncate(&mut list, 1);
    assert_eq!(<List as Sequence>::remaining_capacity(&list), Some(3));

    let empty = ArrayVec::<u8, 0>::new();
    assert_eq!(
      <ArrayVec<u8, 0> as Sequence>::remaining_capacity(&empty),
      Some(0)
    );
  }

  #[test]
  fn reserve_exact_is_a_no_op() {
    let mut list = List::new();
    <List as Sequence>::push(&mut list, 1);
    <List as Sequence>::reserve_exact(&mut list, 100);
    <List as Sequence>::reserve_exact(&mut list, usize::MAX);
    assert_eq!(&list[..], &[1]);
    assert_eq!(<List as Sequence>::remaining_capacity(&list), Some(3));
  }
}

// `SmallVec` spills to the heap past its inline capacity, and the methods go on working there.
#[cfg(feature = "smallvec_1")]
#[test]
fn smallvec_spills() {
  use crate::Sequence;

  type List = smallvec_1::SmallVec<[u8; 2]>;

  let mut list = List::new();
  <List as Sequence>::extend_from(&mut list, [1u8, 2, 3, 4, 5]);
  assert!(list.spilled());
  <List as Sequence>::insert(&mut list, 0, 0);
  assert_eq!(<List as Sequence>::remove(&mut list, 5), 5);
  assert_eq!(<List as Sequence>::as_slice(&list), &[0, 1, 2, 3, 4]);
}

// A fixed capacity: `push`, `insert` and `extend_from` panic where `ArrayVec`'s own do.
#[cfg(feature = "arrayvec_0_7")]
mod arrayvec_full {
  use arrayvec_0_7::ArrayVec;

  use crate::Sequence;

  type List = ArrayVec<u8, 2>;

  fn full() -> List {
    let mut list = List::new();
    list.push(1);
    list.push(2);
    list
  }

  #[test]
  #[should_panic]
  fn push() {
    <List as Sequence>::push(&mut full(), 3);
  }

  #[test]
  #[should_panic]
  fn insert() {
    <List as Sequence>::insert(&mut full(), 0, 3);
  }

  #[test]
  #[should_panic]
  fn extend_from() {
    <List as Sequence>::extend_from(&mut full(), [3u8]);
  }

  #[test]
  fn a_list_with_room_takes_its_items() {
    let mut list = List::new();
    <List as Sequence>::extend_from(&mut list, [1u8, 2]);
    assert_eq!(<List as Sequence>::as_slice(&list), &[1, 2]);
    assert_eq!(<List as Sequence>::pop(&mut list), Some(2));
    <List as Sequence>::push(&mut list, 3);
    assert_eq!(<List as Sequence>::as_slice(&list), &[1, 3]);
  }
}

// A type that writes only the required methods keeps the provided `extend_from`, which pushes each
// item.
#[cfg(any(feature = "std", feature = "alloc"))]
mod provided {
  use std::vec::Vec;

  use crate::Sequence;

  struct Counting {
    items: Vec<u8>,
    pushes: usize,
  }

  impl Sequence for Counting {
    type Item = u8;

    fn as_slice(&self) -> &[u8] {
      self.items.as_slice()
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
      self.items.as_mut_slice()
    }

    fn push(&mut self, item: u8) {
      self.pushes += 1;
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
  }

  #[test]
  fn extend_from_pushes_each_item() {
    let mut list = Counting {
      items: Vec::new(),
      pushes: 0,
    };
    <Counting as Sequence>::extend_from(&mut list, [1u8, 2, 3]);
    assert_eq!(list.pushes, 3);
    assert_eq!(<Counting as Sequence>::as_slice(&list), &[1, 2, 3]);
  }

  #[test]
  fn reserve_exact_and_remaining_capacity_use_defaults() {
    let mut list = Counting {
      items: Vec::new(),
      pushes: 0,
    };
    assert_eq!(<Counting as Sequence>::remaining_capacity(&list), None);
    <Counting as Sequence>::reserve_exact(&mut list, 100);
    <Counting as Sequence>::reserve_exact(&mut list, usize::MAX);
    assert_eq!(list.items.capacity(), 0);
    assert_eq!(list.pushes, 0);
  }
}

#[allow(unused_macros)]
macro_rules! optional_sequence_tests {
  ($name:ident, $list:ty) => {
    mod $name {
      use crate::{Item, OptionalSequence, Sequence};

      type Inner = $list;
      type Opt = Option<Inner>;

      fn make(items: &[u8]) -> Inner {
        items.iter().copied().collect()
      }

      #[test]
      fn sequence_reads_distinguish_none_empty_and_non_empty() {
        let none: Opt = None;
        let empty: Opt = Some(make(&[]));
        let full: Opt = Some(make(&[1, 2, 3]));

        assert_eq!(<Opt as Sequence>::as_slice(&none), &[0u8; 0][..]);
        assert_eq!(<Opt as Sequence>::as_slice(&empty), &[0u8; 0][..]);
        assert_eq!(<Opt as Sequence>::as_slice(&full), &[1, 2, 3]);
        assert!(none.is_none());
        assert!(empty.is_some());
      }

      #[test]
      fn sequence_writes_that_add_create_collection() {
        let mut none: Opt = None;
        <Opt as Sequence>::push(&mut none, 10);
        assert_eq!(none.as_deref(), Some(&[10][..]));

        let mut empty: Opt = Some(make(&[]));
        <Opt as Sequence>::push(&mut empty, 20);
        assert_eq!(empty.as_deref(), Some(&[20][..]));

        let mut none_insert: Opt = None;
        <Opt as Sequence>::insert(&mut none_insert, 0, 7);
        assert_eq!(none_insert.as_deref(), Some(&[7][..]));

        let mut none_extend: Opt = None;
        <Opt as Sequence>::extend_from(&mut none_extend, [1u8, 2]);
        assert_eq!(none_extend.as_deref(), Some(&[1, 2][..]));

        // `extend_from` runs `get_or_insert_with(Default::default)` first even for an empty iter.
        let mut none_extend_empty: Opt = None;
        <Opt as Sequence>::extend_from(&mut none_extend_empty, core::iter::empty::<u8>());
        assert!(none_extend_empty.is_some());
        assert_eq!(none_extend_empty.as_deref(), Some(&[0u8; 0][..]));

        let item: Item<Opt> = 5;
        let mut list: Opt = Some(make(&[1, 3]));
        <Opt as Sequence>::insert(&mut list, 1, item);
        assert_eq!(list.as_deref(), Some(&[1, 5, 3][..]));
      }

      #[test]
      #[should_panic]
      fn sequence_remove_on_none_panics() {
        let mut none: Opt = None;
        let _ = <Opt as Sequence>::remove(&mut none, 0);
      }

      #[test]
      #[should_panic]
      fn sequence_insert_past_end_on_none_panics() {
        let mut none: Opt = None;
        <Opt as Sequence>::insert(&mut none, 1, 9);
      }

      #[test]
      fn sequence_in_place_edits_leave_none_unchanged() {
        let mut none: Opt = None;
        assert!(<Opt as Sequence>::as_mut_slice(&mut none).is_empty());
        assert_eq!(<Opt as Sequence>::pop(&mut none), None);
        let mut called = false;
        <Opt as Sequence>::retain(&mut none, |_| {
          called = true;
          true
        });
        assert!(!called);
        <Opt as Sequence>::truncate(&mut none, 0);
        <Opt as Sequence>::reserve_exact(&mut none, 16);
        assert!(none.is_none());

        let mut empty: Opt = Some(make(&[]));
        assert!(<Opt as Sequence>::as_mut_slice(&mut empty).is_empty());
        assert_eq!(<Opt as Sequence>::pop(&mut empty), None);
        <Opt as Sequence>::retain(&mut empty, |_| true);
        <Opt as Sequence>::truncate(&mut empty, 0);
        assert!(empty.is_some());
        assert_eq!(empty.as_deref(), Some(&[0u8; 0][..]));

        let mut full: Opt = Some(make(&[1, 2, 3, 4]));
        <Opt as Sequence>::as_mut_slice(&mut full)[0] = 9;
        assert_eq!(<Opt as Sequence>::remove(&mut full, 1), 2);
        assert_eq!(<Opt as Sequence>::pop(&mut full), Some(4));
        <Opt as Sequence>::retain(&mut full, |x| *x > 3);
        assert_eq!(full.as_deref(), Some(&[9][..]));
        <Opt as Sequence>::truncate(&mut full, 0);
        assert!(full.is_some());
        assert_eq!(full.as_deref(), Some(&[0u8; 0][..]));
      }

      #[test]
      fn sequence_remaining_capacity_on_none_matches_default() {
        let none: Opt = None;
        let default_rem = <Inner as Sequence>::remaining_capacity(&Inner::default());
        assert_eq!(<Opt as Sequence>::remaining_capacity(&none), default_rem);

        let full: Opt = Some(make(&[1, 2]));
        assert_eq!(
          <Opt as Sequence>::remaining_capacity(&full),
          <Inner as Sequence>::remaining_capacity(full.as_ref().unwrap())
        );
      }

      #[test]
      fn optional_sequence_combinators_distinguish_all_three_states() {
        let none: Opt = None;
        let empty: Opt = Some(make(&[]));
        let full: Opt = Some(make(&[2, 4]));

        assert_eq!(<Opt as OptionalSequence>::map(&none, Inner::len), None);
        assert_eq!(<Opt as OptionalSequence>::map(&empty, Inner::len), Some(0));
        assert_eq!(<Opt as OptionalSequence>::map(&full, Inner::len), Some(2));

        assert_eq!(<Opt as OptionalSequence>::map_or(&none, 99, Inner::len), 99);
        assert_eq!(<Opt as OptionalSequence>::map_or(&empty, 99, Inner::len), 0);
        assert_eq!(<Opt as OptionalSequence>::map_or(&full, 99, Inner::len), 2);

        let mut fallback_calls = 0usize;
        assert_eq!(
          <Opt as OptionalSequence>::map_or_else(
            &none,
            || {
              fallback_calls += 1;
              77
            },
            Inner::len,
          ),
          77
        );
        assert_eq!(fallback_calls, 1);
        assert_eq!(
          <Opt as OptionalSequence>::map_or_else(
            &empty,
            || {
              fallback_calls += 1;
              77
            },
            Inner::len,
          ),
          0
        );
        assert_eq!(fallback_calls, 1);
        assert_eq!(
          <Opt as OptionalSequence>::map_or_else(&full, || 77, Inner::len),
          2
        );

        assert!(!<Opt as OptionalSequence>::is_some_and(
          &none,
          Inner::is_empty
        ));
        assert!(<Opt as OptionalSequence>::is_some_and(
          &empty,
          Inner::is_empty
        ));
        assert!(!<Opt as OptionalSequence>::is_some_and(
          &full,
          Inner::is_empty
        ));

        assert!(<Opt as OptionalSequence>::is_none_or(
          &none,
          Inner::is_empty
        ));
        assert!(<Opt as OptionalSequence>::is_none_or(
          &empty,
          Inner::is_empty
        ));
        assert!(!<Opt as OptionalSequence>::is_none_or(
          &full,
          Inner::is_empty
        ));
      }

      #[test]
      fn optional_sequence_mutators_and_accessors() {
        let mut none: Opt = None;
        let mut called = false;
        assert_eq!(
          <Opt as OptionalSequence>::map_mut(&mut none, |c| {
            called = true;
            c.len()
          }),
          None
        );
        assert!(!called);
        assert!(none.is_none());

        <Opt as OptionalSequence>::map_each(&mut none, |x| *x += 1);
        assert!(none.is_none());

        assert_eq!(<Opt as OptionalSequence>::or_empty(&none), &[0u8; 0][..]);
        assert_eq!(<Opt as OptionalSequence>::as_deref(&none), None);
        assert_eq!(<Opt as OptionalSequence>::as_deref_mut(&mut none), None);
        assert!(none.is_none());
        assert!(<Opt as OptionalSequence>::is_none_or_empty(&none));

        let mut empty: Opt = Some(make(&[]));
        assert_eq!(
          <Opt as OptionalSequence>::map_mut(&mut empty, |c| {
            c.push(1);
            c.len()
          }),
          Some(1)
        );
        assert_eq!(empty.as_deref(), Some(&[1][..]));

        let mut empty_check: Opt = Some(make(&[]));
        assert_eq!(
          <Opt as OptionalSequence>::or_empty(&empty_check),
          &[0u8; 0][..]
        );
        assert_eq!(
          <Opt as OptionalSequence>::as_deref(&empty_check),
          Some(&[0u8; 0][..])
        );
        assert!(
          <Opt as OptionalSequence>::as_deref_mut(&mut empty_check)
            .is_some_and(|slice| slice.is_empty())
        );
        assert!(<Opt as OptionalSequence>::is_none_or_empty(&empty_check));

        let mut full: Opt = Some(make(&[1, 2, 3]));
        assert_eq!(<Opt as OptionalSequence>::or_empty(&full), &[1, 2, 3]);
        assert_eq!(
          <Opt as OptionalSequence>::as_deref(&full),
          Some(&[1, 2, 3][..])
        );
        assert!(!<Opt as OptionalSequence>::is_none_or_empty(&full));
        if let Some(slice) = <Opt as OptionalSequence>::as_deref_mut(&mut full) {
          slice[0] = 10;
        }
        <Opt as OptionalSequence>::map_each(&mut full, |x| *x *= 2);
        assert_eq!(full.as_deref(), Some(&[20, 4, 6][..]));

        let mut target: Opt = None;
        let inserted = <Opt as OptionalSequence>::or_insert_default(&mut target);
        assert!(inserted.is_empty());
        inserted.push(7);
        assert_eq!(target.as_deref(), Some(&[7][..]));
        // Already `Some`, so `or_insert_default` returns the existing collection.
        let existing = <Opt as OptionalSequence>::or_insert_default(&mut target);
        assert_eq!(existing.as_slice(), &[7]);

        let mut lazy: Opt = None;
        let mut init_calls = 0usize;
        let r = <Opt as OptionalSequence>::or_insert_with(&mut lazy, || {
          init_calls += 1;
          make(&[3, 4])
        });
        assert_eq!(r.as_slice(), &[3, 4]);
        assert_eq!(init_calls, 1);
        let r2 = <Opt as OptionalSequence>::or_insert_with(&mut lazy, || {
          init_calls += 1;
          make(&[9])
        });
        assert_eq!(r2.as_slice(), &[3, 4]);
        assert_eq!(init_calls, 1);

        assert_eq!(
          <Opt as OptionalSequence>::replace(&mut lazy, make(&[8])),
          Some(make(&[3, 4]))
        );
        assert_eq!(lazy.as_deref(), Some(&[8][..]));

        <Opt as OptionalSequence>::set_none(&mut lazy);
        assert!(lazy.is_none());
        assert_eq!(
          <Opt as OptionalSequence>::replace(&mut lazy, make(&[5])),
          None
        );
        assert_eq!(lazy.as_deref(), Some(&[5][..]));
        <Opt as OptionalSequence>::set_none(&mut lazy);
        <Opt as OptionalSequence>::set_none(&mut lazy);
        assert!(lazy.is_none());
      }

      #[test]
      fn optional_sequence_map_into_preserves_presence() {
        let none: Opt = None;
        let empty: Opt = Some(make(&[]));
        let full: Opt = Some(make(&[1, 2, 3]));

        let out_none: Option<Inner> =
          <Opt as OptionalSequence>::map_into(&none, |x| x.saturating_mul(10));
        let out_empty: Option<Inner> =
          <Opt as OptionalSequence>::map_into(&empty, |x| x.saturating_mul(10));
        let out_full: Option<Inner> =
          <Opt as OptionalSequence>::map_into(&full, |x| x.saturating_mul(10));
        assert_eq!(out_none, None);
        assert_eq!(out_empty, Some(make(&[])));
        assert_eq!(out_full, Some(make(&[10, 20, 30])));
      }
    }
  };
}

#[cfg(any(feature = "std", feature = "alloc"))]
optional_sequence_tests!(option_vec, std::vec::Vec<u8>);

#[cfg(feature = "smallvec_1")]
optional_sequence_tests!(option_smallvec, smallvec_1::SmallVec<[u8; 4]>);

#[cfg(feature = "arrayvec_0_7")]
optional_sequence_tests!(option_arrayvec, arrayvec_0_7::ArrayVec<u8, 8>);

#[cfg(feature = "std")]
#[test]
fn option_vec_remove_on_none_panics_without_creating_collection() {
  use std::panic::{AssertUnwindSafe, catch_unwind};
  use std::vec::Vec;

  use crate::Sequence;

  let mut none: Option<Vec<u8>> = None;
  let result = catch_unwind(AssertUnwindSafe(|| {
    <Option<Vec<u8>> as Sequence>::remove(&mut none, 0);
  }));
  assert!(result.is_err());
  assert!(none.is_none());
}

#[cfg(feature = "arrayvec_0_7")]
#[test]
fn option_arrayvec_remaining_capacity_on_none_is_n() {
  use arrayvec_0_7::ArrayVec;

  use crate::Sequence;

  type Opt = Option<ArrayVec<u8, 4>>;

  let mut list: Opt = None;
  assert_eq!(<Opt as Sequence>::remaining_capacity(&list), Some(4));
  <Opt as Sequence>::push(&mut list, 1);
  assert_eq!(<Opt as Sequence>::remaining_capacity(&list), Some(3));
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[test]
fn optional_sequence_works_without_default_on_inner_collection() {
  use std::vec::Vec;

  use crate::{OptionalSequence, Sequence};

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

  let mut opt: Option<NonDefaultSeq> = None;
  assert!(<Option<NonDefaultSeq> as OptionalSequence>::is_none_or_empty(&opt));
  assert_eq!(
    <Option<NonDefaultSeq> as OptionalSequence>::or_empty(&opt),
    &[0u8; 0][..]
  );
  <Option<NonDefaultSeq> as OptionalSequence>::or_insert_with(&mut opt, || {
    NonDefaultSeq(std::vec![2, 3])
  });
  <Option<NonDefaultSeq> as OptionalSequence>::map_each(&mut opt, |x| *x += 1);
  assert_eq!(
    <Option<NonDefaultSeq> as OptionalSequence>::as_deref(&opt),
    Some(&[3, 4][..])
  );
  let doubled: Option<Vec<u16>> =
    <Option<NonDefaultSeq> as OptionalSequence>::map_into(&opt, |x| u16::from(*x) * 2);
  assert_eq!(doubled, Some(std::vec![6, 8]));
  <Option<NonDefaultSeq> as OptionalSequence>::set_none(&mut opt);
  assert!(opt.is_none());
}
