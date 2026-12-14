//! `HipStr`, of `hipstr` 0.8 (feature `hipstr_0_8`), for every backend: `hipstr::HipStr` is the
//! `Arc` one and `hipstr::LocalHipStr` the `Rc` one. Version 0.9 has its own feature, in
//! `hipstr_0_9.rs`.
//!
//! `HipStr::as_str` is a `const fn`, so the read view is `const`. The mutable view is
//! `&mut HipStr`, which is `const` too, since `as_mut_str` can fail on a shared string and
//! returns an `Option`.

use hipstr_0_8::{Backend, string::HipStr};

crate::viewable! {
  impl ['borrow, B: Backend] HipStr<'borrow, B> {
    view<'a>(string) -> &'a str { string.as_str() }
    view_ref<'a>(string) -> &'a HipStr<'borrow, B> { string }
    view_mut<'a>(string) -> &'a mut HipStr<'borrow, B> { string }
    view_ref_mut<'a>(string) -> &'a mut HipStr<'borrow, B> { string }
  }
}
