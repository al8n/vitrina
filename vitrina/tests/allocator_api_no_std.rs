//! `allocator_api` with `alloc` and no `std` (`#![no_std]`).
#![no_std]
// `allocator_api` requires Rust 1.100 (`core::alloc::Allocator`), above the crate's 1.87 MSRV.
#![allow(clippy::incompatible_msrv)]

extern crate alloc;

use alloc::{boxed::Box, vec::Vec};
use core::{
  alloc::{AllocError, Allocator, Layout},
  ptr::NonNull,
};

use vitrina::{Layer, Nested, Sequence, View, Viewable, ViewableMut, layer};

#[derive(Clone, Copy)]
struct GlobalWrap(usize);

unsafe impl Allocator for GlobalWrap {
  fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
    alloc::alloc::Global.allocate(layout)
  }

  unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
    unsafe { alloc::alloc::Global.deallocate(ptr, layout) }
  }
}

#[derive(View)]
#[view(new)]
struct Packet<A: Allocator> {
  #[view(get(const), mut(const), vec(item = byte, take = false, replace))]
  bytes: Vec<u8, A>,
  #[view(get(const), mut(const), vec(take = false, replace))]
  qualified: alloc::vec::Vec<u16, A>,
  #[view(get(const), mut(const), replace)]
  header: Box<[u8], A>,
}

#[test]
fn alloc_without_std_supports_custom_allocator() {
  fn check_layers<A: Allocator>()
  where
    Vec<u8, A>: Layer<Kind = layer::List> + Nested<Inside = u8>,
    Box<[u8], A>: Layer<Kind = layer::Pointer> + Nested<Inside = [u8]>,
  {
  }

  check_layers::<GlobalWrap>();

  let a = GlobalWrap(1);
  let mut bytes = Vec::new_in(a);
  bytes.push(1);
  let mut qualified = alloc::vec::Vec::new_in(a);
  qualified.push(7);
  let mut hdr = Vec::new_in(a);
  hdr.push(9);
  let mut pkt = Packet::new(bytes, qualified, hdr.into_boxed_slice());

  pkt.push_byte(2);
  pkt.qualified_push(8);
  assert_eq!(pkt.bytes(), &[1, 2]);
  assert_eq!(pkt.qualified(), &[7, 8]);
  assert_eq!(pkt.header(), &[9]);
  assert_eq!(Viewable::view(&pkt.bytes), &[1, 2]);
  assert_eq!(ViewableMut::view_mut(&mut pkt.bytes), &mut [1, 2]);
  assert_eq!(Sequence::as_slice(&pkt.bytes), &[1, 2]);

  let old = pkt.replace_bytes(Vec::new_in(a));
  assert_eq!(old.as_slice(), &[1, 2]);
  assert_eq!(old.allocator().0, 1);
}
