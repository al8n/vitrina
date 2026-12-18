//! The `Sequence` trait, the list shape, and its impls for `Vec`, `SmallVec` and `ArrayVec`.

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

/// The list shape: a growable sequence of items, for the method families of the `vec` word.
///
/// It is implemented for `Vec<T>`, for `SmallVec<A>` (feature `smallvec_1`) and for
/// `ArrayVec<T, N>` (feature `arrayvec_0_7`). The generated methods of a `vec` field call it by
/// path, so any type that implements it can be a `vec` field.
///
/// The required methods are the ones every list has. A growable list panics where its own
/// inherent method does: an index past the end for `insert` and `remove`, and for a fixed
/// capacity (`ArrayVec`) a `push` or `insert` when the list is full.
///
/// After 1.0, `Sequence` grows only by provided methods, so that an impl written before a release
/// keeps compiling after it.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `vitrina::Sequence`",
  label = "this type is not a sequence",
  note = "`vec` is written on a field whose type has no `Sequence` impl: remove the word, or implement `vitrina::Sequence` for the type; an `Option<Vec<T>>` field takes `option`, not `vec`"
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
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl<T> Sequence for Vec<T> {
  type Item = T;

  fn as_slice(&self) -> &[T] {
    Vec::<T>::as_slice(self)
  }

  fn as_mut_slice(&mut self) -> &mut [T] {
    Vec::<T>::as_mut_slice(self)
  }

  fn push(&mut self, item: T) {
    Vec::<T>::push(self, item)
  }

  fn insert(&mut self, index: usize, item: T) {
    Vec::<T>::insert(self, index, item)
  }

  fn remove(&mut self, index: usize) -> T {
    Vec::<T>::remove(self, index)
  }

  fn pop(&mut self) -> Option<T> {
    Vec::<T>::pop(self)
  }

  fn retain<P: FnMut(&T) -> bool>(&mut self, pred: P) {
    Vec::<T>::retain(self, pred)
  }

  fn truncate(&mut self, len: usize) {
    Vec::<T>::truncate(self, len)
  }

  fn extend_from<I: IntoIterator<Item = T>>(&mut self, iter: I) {
    <Vec<T> as Extend<T>>::extend(self, iter)
  }

  fn reserve_exact(&mut self, additional: usize) {
    Vec::<T>::reserve_exact(self, additional)
  }
}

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

#[cfg(test)]
mod tests;
