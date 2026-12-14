//! `CompactString`, of `compact_str` 0.10 (feature `compact_str_0_10`).
//!
//! `as_str` is not a `const fn` in 0.10.0, so the read view is runtime. `as_mut_str` would
//! convert a static literal (`CompactString::const_new`) to a heap buffer and copy its bytes, so
//! the mutable view is `&mut CompactString`, which is `const`.

use compact_str_0_10::CompactString;

crate::viewable! {
  const_mut impl [] CompactString {
    view<'a>(string) -> &'a str { string.as_str() }
    view_ref<'a>(string) -> &'a CompactString { string }
    view_mut<'a>(string) -> &'a mut CompactString { string }
    view_ref_mut<'a>(string) -> &'a mut CompactString { string }
  }
}
