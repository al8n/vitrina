//! The `Sequence` and `OptionalSequence` traits, the list shape, and their impls for `Vec`,
//! `SmallVec`, `ArrayVec` and `Option<C>`.

// Every impl forwards to an inherent method by a path, and a path to a method the type does not
// have resolves to the trait method being written: the impl then calls itself. rustc only warns
// about that by default.
#![deny(unconditional_recursion)]

#[cfg(feature = "arrayvec_0_7")]
use arrayvec_0_7::ArrayVec;
#[cfg(feature = "smallvec_1")]
use smallvec_1::{Array, SmallVec};
#[cfg(any(feature = "std", feature = "alloc"))]
use std::vec::Vec;

/// The list shape: a growable sequence of items, for the method families of the `seq` word.
///
/// It is implemented for `Vec<T>`, for `SmallVec<A>` (feature `smallvec_1`), for
/// `ArrayVec<T, N>` (feature `arrayvec_0_7`), and for `Option<C>` where `C: Sequence + Default`.
/// The generated methods of a `seq` field call it by path, so any type that implements it can be
/// a `seq` field.
///
/// The required methods are the ones every list has. A growable list panics where its own
/// inherent method does: an index past the end for `insert` and `remove`, and for a fixed
/// capacity (`ArrayVec`) a `push` or `insert` when the list is full.
///
/// On `Option<C>`, `None` reads as empty (`as_slice` is `&[]`), in-place edits (`pop`, `retain`,
/// `truncate`, `as_mut_slice`, `reserve_exact`) do nothing on `None` without creating a
/// collection (`remove` panics as on an empty list without creating one), writes that add
/// (`push`, `insert`, `extend_from`) initialize with `C::default()` first, and
/// `remaining_capacity` on `None` returns `C::default().remaining_capacity()`.
///
/// After 1.0, `Sequence` grows only by provided methods, so that an impl written before a release
/// keeps compiling after it.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `vitrina::Sequence`",
  label = "this type is not a sequence",
  note = "`seq` is written on a field whose type has no `Sequence` impl: remove the word, or implement `vitrina::Sequence` for the type; `Option<C>` implements `Sequence` when `C: Sequence + Default`"
)]
pub trait Sequence {
  /// The type of an item.
  type Item;

  /// Returns the items, in order.
  fn as_slice(&self) -> &[Self::Item];

  /// Returns the items, in order, for mutation.
  fn as_mut_slice(&mut self) -> &mut [Self::Item];

  /// Appends `item`.
  ///
  /// # Panics
  ///
  /// Panics when the list has a fixed capacity and is full.
  fn push(&mut self, item: Self::Item);

  /// Inserts `item` at `index`, shifting every later item to the right.
  ///
  /// # Panics
  ///
  /// Panics when `index` is greater than the length, and when the list has a fixed capacity and
  /// is full.
  fn insert(&mut self, index: usize, item: Self::Item);

  /// Removes and returns the item at `index`, shifting every later item to the left.
  ///
  /// # Panics
  ///
  /// Panics when `index` is not less than the length.
  fn remove(&mut self, index: usize) -> Self::Item;

  /// Removes and returns the last item, or `None` when the list is empty.
  fn pop(&mut self) -> Option<Self::Item>;

  /// Keeps the items for which `pred` is true, in order, and drops the rest.
  fn retain<P: FnMut(&Self::Item) -> bool>(&mut self, pred: P);

  /// Shortens the list to `len` items, and does nothing when it is already that short. It keeps
  /// the allocation, as `Vec::truncate` does.
  fn truncate(&mut self, len: usize);

  /// Appends every item of `iter`.
  ///
  /// The provided body is one `push` per item. `Vec`, `SmallVec` and `ArrayVec` override it with
  /// their own `Extend`, which reserves once from the iterator's size hint, and so is several
  /// times faster from a source that knows its length, such as a slice.
  ///
  /// It is not named `extend`: a trait method of that name in scope makes every `list.extend(..)`
  /// in the module ambiguous with `Extend::extend`.
  ///
  /// # Panics
  ///
  /// Panics when the list has a fixed capacity and `iter` yields more items than fit.
  fn extend_from<I: IntoIterator<Item = Self::Item>>(&mut self, iter: I) {
    for item in iter {
      self.push(item)
    }
  }

  /// Reserves capacity for at least `additional` more items to be inserted, without deliberately
  /// over-allocating.
  ///
  /// This is an advisory hint, never a correctness requirement: a caller must not rely on a
  /// specific post-call capacity, and an implementation that does not pre-allocate (such as a
  /// fixed-capacity list) may leave it as a no-op. The provided body does nothing.
  ///
  /// `Vec` and `SmallVec` (`smallvec_1`) override it with their own `reserve_exact`. `ArrayVec`
  /// (`arrayvec_0_7`) keeps the default no-op.
  ///
  /// # Panics
  ///
  /// Implementations that allocate (such as `Vec` and `SmallVec`) may panic when the new capacity
  /// overflows `usize` or exceeds `isize::MAX` bytes, as their inherent `reserve_exact` does.
  /// Callers reading an untrusted length should bound `additional` before calling this method.
  fn reserve_exact(&mut self, additional: usize) {
    let _ = additional;
  }

  /// Returns how many more items a fixed-capacity list can hold without overflowing, or `None`
  /// when the list can grow.
  ///
  /// This is an advisory hint, never a correctness requirement: `Some(n)` lets a caller refuse an
  /// oversized batch before pushing, while `None` does not guarantee that arbitrary growth will
  /// succeed (an allocation can still fail, or a custom bounded type that keeps the default can
  /// still panic on `push`). The provided body returns `None`.
  ///
  /// `ArrayVec` (`arrayvec_0_7`) overrides it to return `Some(self.capacity() - self.len())`.
  /// `Vec` and `SmallVec` (`smallvec_1`) keep the default `None`.
  fn remaining_capacity(&self) -> Option<usize> {
    None
  }
}

/// The type of an item that [`Sequence`] names.
pub type Item<F> = <F as Sequence>::Item;

// `Type::method` names the inherent method, which wins over a trait method of the same name, and
// `<Type as Extend<_>>::extend` is the one `Extend` impl.
#[cfg(any(feature = "std", feature = "alloc"))]
macro_rules! impl_vec_sequence {
  ([$($g:tt)*] $vec:ty) => {
    #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
    impl<$($g)*> Sequence for $vec {
      type Item = T;

      fn as_slice(&self) -> &[T] {
        <$vec>::as_slice(self)
      }

      fn as_mut_slice(&mut self) -> &mut [T] {
        <$vec>::as_mut_slice(self)
      }

      fn push(&mut self, item: T) {
        <$vec>::push(self, item)
      }

      fn insert(&mut self, index: usize, item: T) {
        <$vec>::insert(self, index, item)
      }

      fn remove(&mut self, index: usize) -> T {
        <$vec>::remove(self, index)
      }

      fn pop(&mut self) -> Option<T> {
        <$vec>::pop(self)
      }

      fn retain<P: FnMut(&T) -> bool>(&mut self, pred: P) {
        <$vec>::retain(self, pred)
      }

      fn truncate(&mut self, len: usize) {
        <$vec>::truncate(self, len)
      }

      fn extend_from<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        <$vec as Extend<T>>::extend(self, iter)
      }

      fn reserve_exact(&mut self, additional: usize) {
        <$vec>::reserve_exact(self, additional)
      }
    }
  };
}

#[cfg(all(
  any(feature = "std", feature = "alloc"),
  not(feature = "allocator_api")
))]
impl_vec_sequence!([T] Vec<T>);
#[cfg(all(any(feature = "std", feature = "alloc"), feature = "allocator_api"))]
impl_vec_sequence!([T, A: core::alloc::Allocator] Vec<T, A>);

// `SmallVec::retain` passes `&mut Item` to its predicate.
#[cfg(feature = "smallvec_1")]
#[cfg_attr(docsrs, doc(cfg(feature = "smallvec_1")))]
impl<A: Array> Sequence for SmallVec<A> {
  type Item = A::Item;

  fn as_slice(&self) -> &[A::Item] {
    SmallVec::<A>::as_slice(self)
  }

  fn as_mut_slice(&mut self) -> &mut [A::Item] {
    SmallVec::<A>::as_mut_slice(self)
  }

  fn push(&mut self, item: A::Item) {
    SmallVec::<A>::push(self, item)
  }

  fn insert(&mut self, index: usize, item: A::Item) {
    SmallVec::<A>::insert(self, index, item)
  }

  fn remove(&mut self, index: usize) -> A::Item {
    SmallVec::<A>::remove(self, index)
  }

  fn pop(&mut self) -> Option<A::Item> {
    SmallVec::<A>::pop(self)
  }

  fn retain<P: FnMut(&A::Item) -> bool>(&mut self, mut pred: P) {
    SmallVec::<A>::retain(self, |item| pred(item))
  }

  fn truncate(&mut self, len: usize) {
    SmallVec::<A>::truncate(self, len)
  }

  fn extend_from<I: IntoIterator<Item = A::Item>>(&mut self, iter: I) {
    <SmallVec<A> as Extend<A::Item>>::extend(self, iter)
  }

  fn reserve_exact(&mut self, additional: usize) {
    SmallVec::<A>::reserve_exact(self, additional)
  }
}

// `push`, `insert` and `extend_from` panic when the `ArrayVec` is full, as the type's own do.
// `ArrayVec::retain` passes `&mut Item` to its predicate.
#[cfg(feature = "arrayvec_0_7")]
#[cfg_attr(docsrs, doc(cfg(feature = "arrayvec_0_7")))]
impl<T, const N: usize> Sequence for ArrayVec<T, N> {
  type Item = T;

  fn as_slice(&self) -> &[T] {
    ArrayVec::<T, N>::as_slice(self)
  }

  fn as_mut_slice(&mut self) -> &mut [T] {
    ArrayVec::<T, N>::as_mut_slice(self)
  }

  fn push(&mut self, item: T) {
    ArrayVec::<T, N>::push(self, item)
  }

  fn insert(&mut self, index: usize, item: T) {
    ArrayVec::<T, N>::insert(self, index, item)
  }

  fn remove(&mut self, index: usize) -> T {
    ArrayVec::<T, N>::remove(self, index)
  }

  fn pop(&mut self) -> Option<T> {
    ArrayVec::<T, N>::pop(self)
  }

  fn retain<P: FnMut(&T) -> bool>(&mut self, mut pred: P) {
    ArrayVec::<T, N>::retain(self, |item| pred(item))
  }

  fn truncate(&mut self, len: usize) {
    ArrayVec::<T, N>::truncate(self, len)
  }

  fn extend_from<I: IntoIterator<Item = T>>(&mut self, iter: I) {
    <ArrayVec<T, N> as Extend<T>>::extend(self, iter)
  }

  fn remaining_capacity(&self) -> Option<usize> {
    Some(ArrayVec::<T, N>::remaining_capacity(self))
  }
}

fn empty_sequence<C: Sequence + Default>() -> C {
  let mut inner = C::default();
  <C as Sequence>::truncate(&mut inner, 0);
  inner
}

impl<C: Sequence + Default> Sequence for Option<C> {
  type Item = C::Item;

  fn as_slice(&self) -> &[C::Item] {
    match self {
      Some(inner) => <C as Sequence>::as_slice(inner),
      None => &[],
    }
  }

  fn as_mut_slice(&mut self) -> &mut [C::Item] {
    match self {
      Some(inner) => <C as Sequence>::as_mut_slice(inner),
      None => &mut [],
    }
  }

  fn push(&mut self, item: C::Item) {
    match self {
      Some(inner) => <C as Sequence>::push(inner, item),
      None => {
        let mut inner = empty_sequence::<C>();
        <C as Sequence>::push(&mut inner, item);
        *self = Some(inner);
      }
    }
  }

  fn insert(&mut self, index: usize, item: C::Item) {
    match self {
      Some(inner) => <C as Sequence>::insert(inner, index, item),
      None => {
        let mut inner = empty_sequence::<C>();
        <C as Sequence>::insert(&mut inner, index, item);
        *self = Some(inner);
      }
    }
  }

  fn remove(&mut self, index: usize) -> C::Item {
    match self {
      Some(inner) => <C as Sequence>::remove(inner, index),
      None => panic!("removal index (is {index}) should be < len (is 0)"),
    }
  }

  fn pop(&mut self) -> Option<C::Item> {
    Option::as_mut(self).and_then(<C as Sequence>::pop)
  }

  fn retain<P: FnMut(&C::Item) -> bool>(&mut self, pred: P) {
    if let Some(inner) = self {
      <C as Sequence>::retain(inner, pred);
    }
  }

  fn truncate(&mut self, len: usize) {
    if let Some(inner) = self {
      <C as Sequence>::truncate(inner, len);
    }
  }

  fn extend_from<I: IntoIterator<Item = C::Item>>(&mut self, iter: I) {
    match self {
      Some(inner) => <C as Sequence>::extend_from(inner, iter),
      None => {
        let mut inner = empty_sequence::<C>();
        <C as Sequence>::extend_from(&mut inner, iter);
        *self = Some(inner);
      }
    }
  }

  fn reserve_exact(&mut self, additional: usize) {
    if let Some(inner) = self {
      <C as Sequence>::reserve_exact(inner, additional);
    }
  }

  fn remaining_capacity(&self) -> Option<usize> {
    match self {
      Some(inner) => <C as Sequence>::remaining_capacity(inner),
      None => <C as Sequence>::remaining_capacity(&empty_sequence::<C>()),
    }
  }
}

/// Accessors exclusive to an optional [`Sequence`], for the rows of the `optional(seq)` table.
///
/// Implemented for `Option<C>` whenever `C: Sequence`. Every operation is an associated function
/// taking `this: &Self` or `this: &mut Self` built on [`as_option`](Self::as_option) and
/// [`as_option_mut`](Self::as_option_mut), so generated `optional(seq)` rows forward to a single UFCS
/// call, absent (`None`) stays distinct from present-and-empty (`Some(empty)`), and importing this
/// trait never changes dot-method resolution on `Option<C>` or `&Option<C>` (including when `C:
/// Copy`).
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `vitrina::OptionalSequence`",
  label = "this type is not an optional sequence",
  note = "`optional(seq)` is written on a field whose type has no `OptionalSequence` impl: use `Option<C>` where `C: Sequence`, or implement `vitrina::OptionalSequence` for the type"
)]
pub trait OptionalSequence {
  /// The item type of [`Collection`](Self::Collection).
  type Item;

  /// The underlying [`Sequence`] inside the `Option`.
  type Collection: Sequence<Item = Self::Item>;

  /// Borrows the inner sequence, if present.
  fn as_option(this: &Self) -> Option<&Self::Collection>;

  /// Borrows the enclosing `Option` mutably.
  fn as_option_mut(this: &mut Self) -> &mut Option<Self::Collection>;

  /// Applies `f` to a shared reference to the inner sequence if present, returning `None` when
  /// absent.
  fn map<'a, R, F>(this: &'a Self, f: F) -> Option<R>
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map(Self::as_option(this), f)
  }

  /// Applies `f` to a shared reference to the inner sequence if present, or returns `default`.
  fn map_or<'a, R, F>(this: &'a Self, default: R, f: F) -> R
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map_or(Self::as_option(this), default, f)
  }

  /// Applies `f` to a shared reference to the inner sequence if present, or computes a fallback
  /// with `default`.
  fn map_or_else<'a, R, D, F>(this: &'a Self, default: D, f: F) -> R
  where
    Self::Collection: 'a,
    D: FnOnce() -> R,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map_or_else(Self::as_option(this), default, f)
  }

  /// Returns `true` if the sequence is present and satisfies `f`, or `false` when absent.
  fn is_some_and<'a, F>(this: &'a Self, f: F) -> bool
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> bool,
  {
    Option::is_some_and(Self::as_option(this), f)
  }

  /// Returns `true` if the sequence is absent or satisfies `f`.
  fn is_none_or<'a, F>(this: &'a Self, f: F) -> bool
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> bool,
  {
    Option::is_none_or(Self::as_option(this), f)
  }

  /// Applies `f` to a mutable reference to the inner sequence if present, and does nothing on
  /// `None` without creating a collection.
  fn map_mut<'a, R, F>(this: &'a mut Self, f: F) -> Option<R>
  where
    Self::Collection: 'a,
    F: FnOnce(&'a mut Self::Collection) -> R,
  {
    Option::map(Option::as_mut(Self::as_option_mut(this)), f)
  }

  /// Edits every item of the inner sequence in place with `f`, and does nothing on `None` without
  /// creating a collection.
  fn map_each<F>(this: &mut Self, mut f: F)
  where
    F: FnMut(&mut Self::Item),
  {
    if let Some(collection) = Option::as_mut(Self::as_option_mut(this)) {
      for item in <Self::Collection as Sequence>::as_mut_slice(collection) {
        f(item);
      }
    }
  }

  /// Maps every item of the inner sequence with `f` and collects into `B`, preserving presence:
  /// `None` stays `None` and `Some(c)` becomes `Some(c.as_slice().iter().map(f).collect())`.
  fn map_into<'a, B, U, F>(this: &'a Self, f: F) -> Option<B>
  where
    Self::Collection: 'a,
    Self::Item: 'a,
    F: FnMut(&'a Self::Item) -> U,
    B: FromIterator<U>,
  {
    Option::map(Self::as_option(this), |collection| {
      <Self::Collection as Sequence>::as_slice(collection)
        .iter()
        .map(f)
        .collect()
    })
  }

  /// Returns the items as a slice, or `&[]` when absent.
  fn or_empty(this: &Self) -> &[Self::Item] {
    Option::map_or(
      Self::as_option(this),
      &[],
      <Self::Collection as Sequence>::as_slice,
    )
  }

  /// Borrows the inner sequence as a slice if present, or returns `None`.
  fn as_deref(this: &Self) -> Option<&[Self::Item]> {
    Option::map(
      Self::as_option(this),
      <Self::Collection as Sequence>::as_slice,
    )
  }

  /// Mutably borrows the inner sequence as a slice if present, or returns `None` without creating
  /// a collection.
  fn as_deref_mut(this: &mut Self) -> Option<&mut [Self::Item]> {
    Option::map(
      Option::as_mut(Self::as_option_mut(this)),
      <Self::Collection as Sequence>::as_mut_slice,
    )
  }

  /// Inserts `Self::Collection::default()` if absent, and returns a mutable reference to the
  /// inner sequence.
  fn or_insert_default(this: &mut Self) -> &mut Self::Collection
  where
    Self::Collection: Default,
  {
    Option::get_or_insert_with(Self::as_option_mut(this), Self::Collection::default)
  }

  /// Inserts the sequence computed by `f` if absent, and returns a mutable reference to it.
  fn or_insert_with<F>(this: &mut Self, f: F) -> &mut Self::Collection
  where
    F: FnOnce() -> Self::Collection,
  {
    Option::get_or_insert_with(Self::as_option_mut(this), f)
  }

  /// Returns `true` if the sequence is absent or contains no items.
  fn is_none_or_empty(this: &Self) -> bool {
    Option::is_none_or(Self::as_option(this), |collection| {
      <Self::Collection as Sequence>::as_slice(collection).is_empty()
    })
  }

  /// Replaces the inner sequence with `new`, returning the previous `Option`.
  fn replace(this: &mut Self, new: Self::Collection) -> Option<Self::Collection> {
    Option::replace(Self::as_option_mut(this), new)
  }

  /// Sets the value to `None`, dropping any present sequence.
  fn set_none(this: &mut Self) {
    *Self::as_option_mut(this) = None;
  }
}

/// The item type of an [`OptionalSequence`]'s inner [`Sequence`].
pub type OptionalItem<F> = <F as OptionalSequence>::Item;

impl<C: Sequence> OptionalSequence for Option<C> {
  type Item = C::Item;
  type Collection = C;

  fn as_option(this: &Self) -> Option<&C> {
    Option::as_ref(this)
  }

  fn as_option_mut(this: &mut Self) -> &mut Option<C> {
    this
  }
}

#[cfg(test)]
mod tests;
