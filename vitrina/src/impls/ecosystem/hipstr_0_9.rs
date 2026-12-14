//! `HipStr`, of `hipstr` 0.9 (feature `hipstr_0_9`), for every backend: `hipstr::HipStr` is the
//! `Arc` one and `hipstr::LocalHipStr` the `Rc` one. The smaller `SmallStr` and `TinyStr`, which
//! 0.9 adds, have no impl.
//!
//! `HipStr::as_str` is a `const fn`, so the read view is `const`. The mutable view is
//! `&mut HipStr`, as in 0.8, and `const` too. 0.9 gives the string a safe `DerefMut`, but it
//! copies a borrowed or shared value first, and a mutable view never allocates or copies.

use hipstr_0_9::{Backend, string::HipStr};

crate::viewable! {
  impl ['borrow, B: Backend] HipStr<'borrow, B> {
    view<'a>(string) -> &'a str { string.as_str() }
    view_ref<'a>(string) -> &'a HipStr<'borrow, B> { string }
    view_mut<'a>(string) -> &'a mut HipStr<'borrow, B> { string }
    view_ref_mut<'a>(string) -> &'a mut HipStr<'borrow, B> { string }
  }
}
