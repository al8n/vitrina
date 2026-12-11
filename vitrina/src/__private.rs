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

/// Builds a `*const T` phantom witness from a shared borrow without moving or retaining the borrow.
///
/// Generated constructor helpers use this to inherit the lifetimes of an `impl Trait`-bearing
/// parameter (`&impl Debug`, `(&str, impl Copy)`) in argument position without constraining `T` to
/// `Sized` or running drop glue in a `const fn`.
pub const fn witness<T: ?Sized>(_: &T) -> ::core::marker::PhantomData<*const T> {
  ::core::marker::PhantomData
}

/// Resolves the return type `R` of a function pointer `fn(&()) -> R` at lifetime `'a`, so that a
/// type path with a hidden lifetime (`ConversionError` for `ConversionError<'a>`) can be evaluated
/// at a named receiver lifetime in both the return type and the `where` clause.
pub trait ReturnAt<'a> {
  type Output;
}

impl<'a, R, F: ::core::ops::FnOnce(&'a ()) -> R> ReturnAt<'a> for F {
  type Output = R;
}

/// The output of `F` (`fn(&()) -> Err`) when its elided input lifetime is `'a`.
pub type ReturnOf<'a, F> = <F as ReturnAt<'a>>::Output;

/// `Result<&'a mut T, ReturnOf<'a, F>>` for a mutable `try_into` setter whose error type may hide a
/// lifetime. As a type alias it imposes no implicit `Sized` bound on `T`.
pub type TrySetResult<'a, T, F> = ::core::result::Result<&'a mut T, <F as ReturnAt<'a>>::Output>;

/// Resolves the pointee type `R` of a function pointer `fn(&()) -> *const R` at lifetime `'a`, so
/// a by-value projection input whose trait lifetime arity or argument lifetimes are not visible in
/// the tokens can still carry a `Sized` predicate in a `where` clause.
pub trait PointeeAt<'a> {
  type Output: ?::core::marker::Sized;
}

impl<'a, R: ?::core::marker::Sized, F: ::core::ops::FnOnce(&'a ()) -> *const R> PointeeAt<'a>
  for F
{
  type Output = R;
}

/// The pointee output of `F` (`fn(&()) -> *const Ty`) when its elided input lifetime is `'a`.
pub type PointeeOf<'a, F> = <F as PointeeAt<'a>>::Output;

/// Marks an `impl` lifetime parameter as used when its other references sit behind `#[cfg]` gates,
/// macro invocations, or method bodies, keeping generated `impl` blocks clean under
/// `#![forbid(single_use_lifetimes)]` without `#[allow]` attributes.
pub trait UseLt<'a> {}

impl<T: ?::core::marker::Sized> UseLt<'_> for T {}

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
