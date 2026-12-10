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
}
