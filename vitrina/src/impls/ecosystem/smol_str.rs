//! `SmolStr`, of `smol_str` 0.3 (feature `smol_str_0_3`).
//!
//! `SmolStr` is immutable, so its mutable view is `&mut SmolStr`, which is `const`. Its `as_str`
//! is not a `const fn` in 0.3.7, so the read view is runtime.

use smol_str_0_3::SmolStr;

crate::viewable! {
  const_mut impl [] SmolStr {
    view(string) -> &'a str { string.as_str() }
    view_ref(string) -> &'a SmolStr { string }
    view_mut(string) -> &'a mut SmolStr { string }
    view_ref_mut(string) -> &'a mut SmolStr { string }
  }
}
