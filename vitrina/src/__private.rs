//! Not public API: the helpers that generated code reaches through `$crate::__private`.

use core::fmt;

pub use cower::Cow;

/// Type-level identity that preserves the default trait-object lifetime bound of `T` when `T` is
/// placed behind `&` or `&mut` (so `&Identity<dyn Error + Send>` keeps `'static` instead of
/// shortening the object lifetime to the borrow lifetime).
///
/// A type alias checks no bound on its parameters, the implicit `Sized` included, so `T` may be
/// unsized without a `?Sized` that `type_alias_bounds` would reject.
pub type Identity<T> = T;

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
    if !a[index].eq_ignore_ascii_case(&b[index]) {
      return false;
    }
    index += 1;
  }
  true
}

/// Borrows the string inside a [`Cow`], including in a `const fn` on Rust 1.87+.
pub const fn cow_as_str<'a>(value: &'a Cow<'_, str>) -> &'a str {
  value.as_str()
}

/// Converts a borrowed or owned string into a `'static` [`Cow`].
///
/// With `std` or `alloc`, copies a borrowed string onto the heap; without either, keeps an
/// already-static owned string and drops a borrowed one to `""`.
pub fn into_owned_str(value: Cow<'_, str>) -> Cow<'static, str> {
  #[cfg(any(feature = "std", feature = "alloc"))]
  {
    Cow::<'static, str>::Owned(value.into_owned())
  }
  #[cfg(not(any(feature = "std", feature = "alloc")))]
  {
    match value.into_repr() {
      cower::CowRepr::Owned(text) => Cow::<'static, str>::Owned(text),
      cower::CowRepr::Borrowed(_) => Cow::<'static, str>::from_static(""),
    }
  }
}

/// Formats a generated enum parse error as `invalid <Ty> "<input>": expected one of ...`.
///
/// Inputs longer than 64 bytes are cut at a UTF-8 character boundary and marked with `…`.
pub fn fmt_parse_error(
  f: &mut fmt::Formatter<'_>,
  ty: &str,
  input: &str,
  expected: &[&str],
) -> fmt::Result {
  const MAX_BYTES: usize = 64;

  if input.len() > MAX_BYTES {
    let mut end = MAX_BYTES;
    while !input.is_char_boundary(end) {
      end -= 1;
    }
    write!(f, "invalid {ty} \"{}\u{2026}\"", &input[..end])?;
  } else {
    write!(f, "invalid {ty} \"{input}\"")?;
  }

  if !expected.is_empty() {
    f.write_str(": expected one of ")?;
    for (index, variant) in expected.iter().enumerate() {
      if index > 0 {
        f.write_str(", ")?;
      }
      f.write_str(variant)?;
    }
  }
  Ok(())
}

#[cfg(test)]
mod tests;
