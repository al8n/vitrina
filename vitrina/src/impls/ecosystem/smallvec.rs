//! `SmallVec`, of `smallvec` 1 (feature `smallvec_1`).
//!
//! `as_slice` and `as_mut_slice` are not `const fn`s in 1.16.6, so every role is runtime.

use smallvec_1::{Array, SmallVec};

crate::viewable! {
  runtime impl [A: Array] SmallVec<A> {
    view(vec) -> &'a [A::Item] { vec }
    view_ref(vec) -> &'a SmallVec<A> { vec }
    view_mut(vec) -> &'a mut [A::Item] { vec }
    view_ref_mut(vec) -> &'a mut SmallVec<A> { vec }
  }
}
