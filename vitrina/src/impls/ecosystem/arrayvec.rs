//! `ArrayVec` and `ArrayString`, of `arrayvec` 0.7 (feature `arrayvec_0_7`).
//!
//! `as_slice`, `as_mut_slice`, `as_str` and `as_mut_str` are not `const fn`s in 0.7.9, so every
//! role is runtime.

use arrayvec_0_7::{ArrayString, ArrayVec};

crate::viewable! {
  runtime impl [T, const CAP: usize] ArrayVec<T, CAP> {
    view<'a>(vec) -> &'a [T] { vec }
    view_ref<'a>(vec) -> &'a ArrayVec<T, CAP> { vec }
    view_mut<'a>(vec) -> &'a mut [T] { vec }
    view_ref_mut<'a>(vec) -> &'a mut ArrayVec<T, CAP> { vec }
  }
}

crate::viewable! {
  runtime impl [const CAP: usize] ArrayString<CAP> {
    view<'a>(string) -> &'a str { string }
    view_ref<'a>(string) -> &'a ArrayString<CAP> { string }
    view_mut<'a>(string) -> &'a mut str { string }
    view_ref_mut<'a>(string) -> &'a mut ArrayString<CAP> { string }
  }
}
