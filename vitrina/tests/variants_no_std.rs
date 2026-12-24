//! `#[vitrina::variants]` in a crate with no `std` and no heap.
#![no_std]

#[vitrina::variants]
#[derive(Clone, Copy, Debug, PartialEq, Eq, vitrina::View)]
#[view(unwrap)]
pub enum Frame<'a, const N: usize> {
  Data {
    bytes: &'a [u8],
  },
  Fixed {
    #[view(get(by = ref))]
    bytes: [u8; N],
  },
  End,
}

#[test]
fn a_struct_needs_no_heap() {
  let data: Frame<'_, 2> = Frame::Data(Data::new(&[1, 2, 3]));
  assert_eq!(data.unwrap_data().bytes(), [1, 2, 3]);
  let fixed: Frame<'_, 2> = Frame::Fixed(Fixed::new([4, 5]));
  assert_eq!(fixed.unwrap_fixed().bytes(), &[4, 5]);
  assert!(Frame::<'_, 2>::End.is_end());
}
