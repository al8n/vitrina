#![allow(dead_code)]

use core::alloc::{Allocator, Layout};
use core::ptr::NonNull;
use std::alloc::{AllocError, System};

use vitrina::View;

#[derive(Clone)]
pub struct Lane(usize);

unsafe impl Allocator for Lane {
  fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
    System.allocate(layout)
  }

  unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
    unsafe { System.deallocate(ptr, layout) }
  }
}

#[derive(View)]
pub struct OptionalLane<A: Allocator> {
  #[view(optional, optional(seq(or_insert_default)))]
  fills: Option<Vec<u32, A>>,
}

fn main() {
  let mut g = OptionalLane::<Lane> { fills: None };
  let _ = g.fills_or_insert_default();
}
