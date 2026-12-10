//! `HipStr`, of `hipstr` 0.9 (feature `hipstr_0_9`), for every backend: `hipstr::HipStr` is the
//! `Arc` one and `hipstr::LocalHipStr` the `Rc` one. The smaller `SmallStr` and `TinyStr`, which
//! 0.9 adds, have no impl.
//!
//! `HipStr::as_str` is a `const fn`, so the read view is `const`. 0.9 gives the string a safe
//! `DerefMut` that copies a borrowed or shared value first, so the mutable view is `&mut str`, as
//! for `String`, and it is runtime: a `const fn` cannot call `deref_mut`. `ref_mut` is
//! `&mut HipStr`, which does not copy. Version 0.8 had no such `DerefMut`, and its mutable view is
//! the `&mut HipStr` (`hipstr_0_8.rs`).

use hipstr_0_9::{Backend, string::HipStr};

crate::viewable! {
  const_read impl ['borrow, B: Backend] HipStr<'borrow, B> {
    view(string) -> &'a str { string.as_str() }
    view_ref(string) -> &'a HipStr<'borrow, B> { string }
    view_mut(string) -> &'a mut str { string }
    view_ref_mut(string) -> &'a mut HipStr<'borrow, B> { string }
  }
}
