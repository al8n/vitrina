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

/// Keeps a type equality dependent on the context of a generated table method.
pub trait Witness<X: ?Sized> {
  /// The original type.
  type Out: ?Sized;
}

impl<X: ?Sized, C: ?Sized> Witness<X> for C {
  type Out = X;
}

/// `X`, with a context used by generated table methods.
pub type Via<X, C> = <C as Witness<X>>::Out;

/// Distinguishes a map's key constraints from its value constraints.
pub struct KeyCtx<C: ?Sized>(core::marker::PhantomData<*const C>);

/// Distinguishes a map's value constraints from its key constraints.
pub struct ValueCtx<C: ?Sized>(core::marker::PhantomData<*const C>);

/// Takes a `map` or `members` field out and leaves its default in its place.
///
/// Its one impl covers every `T: Default`. A generated `take` asks for this trait rather than for
/// `Default`, so its clause never repeats a `Default` predicate that the item states in another
/// spelling of the field's type, which the trait solver would read as a second candidate. It is
/// `Sized`, as `Default` is, so the clause also lets `take` return a field whose type is a
/// parameter declared `?Sized`.
pub trait TakeDefault: Sized {
  /// Takes `*self` out, as `core::mem::take` does.
  fn take_default(&mut self) -> Self;
}

impl<T: Default> TakeDefault for T {
  #[inline]
  fn take_default(&mut self) -> Self {
    core::mem::take(self)
  }
}

/// Keeps the well-formedness of an error type in an isolated helper's return type.
pub trait ErrorTypeWitness<E: ?Sized> {
  /// The original value type.
  type Value: ?Sized;
}

impl<V: ?Sized, E: ?Sized> ErrorTypeWitness<E> for V {
  type Value = V;
}

/// `V`, with the well-formedness of `E` visible to the compiler.
pub type ValueWithError<V, E> = <V as ErrorTypeWitness<E>>::Value;

/// Builds a `*const T` phantom witness from a shared borrow without moving or retaining the borrow.
///
/// Generated constructor helpers use this to inherit the lifetimes of an `impl Trait`-bearing
/// parameter (`&impl Debug`, `(&str, impl Copy)`) in argument position without constraining `T` to
/// `Sized` or running drop glue in a `const fn`.
pub const fn witness<T: ?Sized>(_: &T) -> ::core::marker::PhantomData<*const T> {
  ::core::marker::PhantomData
}

/// Resolves the return type `R` of a function pointer `fn(&()) -> R` at lifetime `'a`, so a type
/// path with a hidden lifetime (`ConversionError` for `ConversionError<'a>`) can be evaluated in a
/// mutable setter's return type and `where` clause. The lifetime may be inferred independently of
/// the receiver borrow.
pub trait ReturnAt<'a> {
  type Output;
}

impl<'a, R, F: ::core::ops::FnOnce(&'a ()) -> R> ReturnAt<'a> for F {
  type Output = R;
}

/// The output of `F` (`fn(&()) -> Err`) when its elided input lifetime is `'a`.
pub type ReturnOf<'a, F> = <F as ReturnAt<'a>>::Output;

/// `Result<&'a mut T, ReturnOf<'a, F>>` for a mutable `try_into` setter whose error contains a
/// visible elided lifetime. As a type alias it imposes no implicit `Sized` bound on `T`.
pub type TrySetResult<'a, T, F> = ::core::result::Result<&'a mut T, <F as ReturnAt<'a>>::Output>;

/// Marks an `impl` lifetime parameter as used when its other references sit behind `#[cfg]` gates,
/// macro invocations, or method bodies, keeping generated `impl` blocks clean under
/// `#![forbid(single_use_lifetimes)]` without `#[allow]` attributes.
pub trait UseLt<'a> {}

impl<T: ?::core::marker::Sized> UseLt<'_> for T {}

use crate::{Optional, OptionalMapping, OptionalSequence, OptionalSet, Sequence};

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

/// Membership check for a [`Sequence`] whose element type implements [`PartialEq`].
///
/// Generated `vec(contains)` methods bound `FieldTy: SequenceContains<__VitrinaI>` on a
/// method-level type parameter so non-`PartialEq` element types still compile unless `contains` is
/// called, without adding an associated-type equality that conflicts with an enclosing
/// `V: Sequence<Item = T>` bound.
pub trait SequenceContains<T> {
  fn contains(&self, value: &T) -> bool;
}

impl<S, T> SequenceContains<T> for S
where
  S: Sequence<Item = T> + ?::core::marker::Sized,
  T: ::core::cmp::PartialEq,
{
  fn contains(&self, value: &T) -> bool {
    <[T]>::contains(<S as Sequence>::as_slice(self), value)
  }
}

/// Forwards [`OptionalMapping::map_into`] without repeating a lifetime-specific `IntoIterator`
/// predicate on generated methods (which would compete with a higher-ranked
/// `for<'a> &'a C: IntoIterator<…>` bound on the enclosing item), while keeping `K` and `V`
/// `?Sized` in the method signature.
pub trait OptionalMappingIter<'a, K: ?::core::marker::Sized, V: ?::core::marker::Sized> {
  fn map_into<B, U, F>(this: &'a Self, f: F) -> ::core::option::Option<B>
  where
    K: 'a,
    V: 'a,
    F: ::core::ops::FnMut(&'a K, &'a V) -> U,
    B: ::core::iter::FromIterator<U>;
}

impl<'a, S, K, V> OptionalMappingIter<'a, K, V> for S
where
  S: OptionalMapping<Key = K, Value = V> + ?::core::marker::Sized,
  S::Collection: 'a,
  K: 'a,
  V: 'a,
  &'a S::Collection: ::core::iter::IntoIterator<Item = (&'a K, &'a V)>,
{
  #[inline]
  fn map_into<B, U, F>(this: &'a Self, f: F) -> ::core::option::Option<B>
  where
    K: 'a,
    V: 'a,
    F: ::core::ops::FnMut(&'a K, &'a V) -> U,
    B: ::core::iter::FromIterator<U>,
  {
    <S as OptionalMapping>::map_into(this, f)
  }
}

/// Forwards [`OptionalSet::map_into`] without repeating a lifetime-specific `IntoIterator`
/// predicate on generated methods (which would compete with a higher-ranked
/// `for<'a> &'a C: IntoIterator<…>` bound on the enclosing item), while keeping `M` `?Sized` in
/// the method signature.
pub trait OptionalSetIter<'a, M: ?::core::marker::Sized> {
  fn map_into<B, U, F>(this: &'a Self, f: F) -> ::core::option::Option<B>
  where
    M: 'a,
    F: ::core::ops::FnMut(&'a M) -> U,
    B: ::core::iter::FromIterator<U>;
}

impl<'a, S, M> OptionalSetIter<'a, M> for S
where
  S: OptionalSet<Member = M> + ?::core::marker::Sized,
  S::Collection: 'a,
  M: 'a,
  &'a S::Collection: ::core::iter::IntoIterator<Item = &'a M>,
{
  #[inline]
  fn map_into<B, U, F>(this: &'a Self, f: F) -> ::core::option::Option<B>
  where
    M: 'a,
    F: ::core::ops::FnMut(&'a M) -> U,
    B: ::core::iter::FromIterator<U>,
  {
    <S as OptionalSet>::map_into(this, f)
  }
}

/// Forwards [`OptionalSequence::or_insert_default`] without repeating a `Default` predicate that
/// the item may state in another spelling of the collection type, while keeping `C` `?Sized` in
/// the method signature.
pub trait OptionalSequenceDefault<C: ?::core::marker::Sized> {
  fn or_insert_default(this: &mut Self) -> &mut C;
}

impl<S, C> OptionalSequenceDefault<C> for S
where
  S: OptionalSequence<Collection = C> + ?::core::marker::Sized,
  C: ::core::default::Default,
{
  #[inline]
  fn or_insert_default(this: &mut Self) -> &mut C {
    <S as OptionalSequence>::or_insert_default(this)
  }
}

/// [`OptionalSequenceDefault`] for [`OptionalMapping`].
pub trait OptionalMappingDefault<C: ?::core::marker::Sized> {
  fn or_insert_default(this: &mut Self) -> &mut C;
}

impl<S, C> OptionalMappingDefault<C> for S
where
  S: OptionalMapping<Collection = C> + ?::core::marker::Sized,
  C: ::core::default::Default,
{
  #[inline]
  fn or_insert_default(this: &mut Self) -> &mut C {
    <S as OptionalMapping>::or_insert_default(this)
  }
}

/// [`OptionalSequenceDefault`] for [`OptionalSet`].
pub trait OptionalSetDefault<C: ?::core::marker::Sized> {
  fn or_insert_default(this: &mut Self) -> &mut C;
}

impl<S, C> OptionalSetDefault<C> for S
where
  S: OptionalSet<Collection = C> + ?::core::marker::Sized,
  C: ::core::default::Default,
{
  #[inline]
  fn or_insert_default(this: &mut Self) -> &mut C {
    <S as OptionalSet>::or_insert_default(this)
  }
}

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
