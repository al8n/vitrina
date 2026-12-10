//! Not public API: the helpers that generated code reaches through `$crate::__private`.

use crate::{Optional, Sequence};

/// Asserts that `F` is an [`Optional`], so that a generated method whose signature does not name
/// `Inner<F>` still reports a field that is not an `Option` with `Optional`'s diagnostic. It is a
/// call in the body, never a clause on the method.
// The type parameter is only a bound, and a call names it by turbofish.
#[allow(clippy::extra_unused_type_parameters)]
pub const fn __assert_optional<F: Optional>() {}

/// Asserts that `F` is a [`Sequence`], for a generated method whose signature does not name
/// `Item<F>`, as [`__assert_optional`] does for `Optional`.
#[allow(clippy::extra_unused_type_parameters)]
pub const fn __assert_sequence<F: Sequence>() {}

/// Whether `a` and `b` are equal when ASCII letters are compared without regard to case.
///
/// The comparison is bytewise, so a byte that is not an ASCII letter, a non-ASCII byte included,
/// must match exactly, and slices of different lengths are never equal. It is a `const fn` that
/// allocates nothing, for the `ignore_case` form of a generated `try_from_str`.
pub const fn eq_ignore_ascii_case(a: &[u8], b: &[u8]) -> bool {
  if a.len() != b.len() {
    return false;
  }

  let mut index = 0;
  while index < a.len() {
    if a[index].to_ascii_lowercase() != b[index].to_ascii_lowercase() {
      return false;
    }
    index += 1;
  }
  true
}

#[cfg(test)]
mod tests;
