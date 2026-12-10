//! `CompactString`, of `compact_str` 0.10 (feature `compact_str_0_10`).
//!
//! `as_str` and `as_mut_str` are not `const fn`s in 0.10.0, so every role is runtime.

use compact_str_0_10::CompactString;

crate::viewable! {
  runtime impl [] CompactString {
    view(string) -> &'a str { string.as_str() }
    view_ref(string) -> &'a CompactString { string }
    view_mut(string) -> &'a mut str { string.as_mut_str() }
    view_ref_mut(string) -> &'a mut CompactString { string }
  }
}
