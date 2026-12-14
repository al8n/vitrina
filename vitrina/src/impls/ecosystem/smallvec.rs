//! `SmallVec`, of `smallvec` 1 (feature `smallvec_1`).
//!
//! `as_slice` and `as_mut_slice` are not `const fn`s in 1.16.6, so every role is runtime.

use smallvec_1::{Array, SmallVec};

crate::viewable! {
  runtime impl [A: Array] SmallVec<A> {
    view<'a>(vec) -> &'a [A::Item] { vec }
    view_ref<'a>(vec) -> &'a SmallVec<A> { vec }
    view_mut<'a>(vec) -> &'a mut [A::Item] { vec }
    view_ref_mut<'a>(vec) -> &'a mut SmallVec<A> { vec }
  }
}
