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
pub struct GenericLane<A: Allocator> {
  #[view(vec)]
  fills: Vec<u32, A>,
}

fn main() {
  let mut g = GenericLane {
    fills: Vec::new_in(Lane(1)),
  };
  let _ = g.take_fills();
}
