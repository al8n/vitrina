//! The `Set` and `SetLookup` traits, the set shape, and their impls for `HashSet`, `BTreeSet` and
//! `IndexSet`.

// Every impl forwards to an inherent method by a path, and a path to a method the type does not
// have resolves to the trait method being written: the impl then calls itself. rustc only warns
// about that by default.
#![deny(unconditional_recursion)]

#[cfg(any(feature = "std", feature = "alloc"))]
use core::borrow::Borrow;
#[cfg(any(feature = "std", feature = "indexmap_2"))]
use core::hash::{BuildHasher, Hash};
#[cfg(any(feature = "std", feature = "alloc"))]
use std::collections::BTreeSet;
#[cfg(feature = "std")]
use std::collections::HashSet;

#[cfg(feature = "indexmap_2")]
use indexmap_2::{Equivalent, IndexSet};

/// The set shape: distinct members, for the method families of the `members` word.
///
/// It is implemented for `HashSet<T, S>` (std), `BTreeSet<T>` (alloc) and `IndexSet<T, S>`
/// (feature `indexmap_2`), each where the set can hold a member. A lookup by a borrowed member is
/// [`SetLookup`]'s.
///
/// After 1.0, `Set` grows only by provided methods.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `vitrina::Set`",
  label = "this type is not a set that can hold a member",
  note = "`members` is written on a field whose type has no `Set` impl: remove the word, or implement `vitrina::Set` for the type",
  note = "vitrina implements it for `HashSet<T, S>` when `T: Eq + Hash` and `S: BuildHasher`, for `BTreeSet<T>` when `T: Ord`, and for `IndexSet<T, S>` (feature `indexmap_2`) as for `HashSet`; an `Option` of a set takes `option`, not `members`"
)]
pub trait Set {
  /// The type of a member.
  type Member;

  /// Returns the number of members.
  fn len(&self) -> usize;

  /// Returns whether the set has no member.
  fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// Adds `member`, and returns whether the set did not hold it. A set with an order keeps a
  /// present member in its place.
  fn insert(&mut self, member: Self::Member) -> bool;

  /// Keeps the members for which `pred` is true, and drops the rest. A set with an order keeps it.
  fn retain<P: FnMut(&Self::Member) -> bool>(&mut self, pred: P);

  /// Removes every member, as the set's own `clear` does.
  fn clear(&mut self);

  /// Adds every member of `iter`. The provided body is one `insert` per member. vitrina's impls
  /// use the set's own `Extend`.
  fn extend_from<I: IntoIterator<Item = Self::Member>>(&mut self, iter: I) {
    for member in iter {
      self.insert(member);
    }
  }

  /// Reserves capacity for at least `additional` more members to be inserted.
  ///
  /// This is an advisory hint, never a correctness requirement: a caller must not rely on a
  /// specific post-call capacity, and a set that does not pre-allocate (such as a tree set) may
  /// leave it as a no-op. The provided body does nothing.
  ///
  /// `HashSet` (std) and `IndexSet` (feature `indexmap_2`) override it with their own `reserve`.
  /// `BTreeSet` keeps the default no-op.
  ///
  /// # Panics
  ///
  /// Implementations that allocate (such as `HashSet` and `IndexSet`) may panic when the new
  /// capacity overflows `usize` or exceeds `isize::MAX` bytes, as their inherent `reserve` does.
  /// Callers reading an untrusted length should bound `additional` before calling this method.
  fn reserve(&mut self, additional: usize) {
    let _ = additional;
  }
}

/// The type of a member that [`Set`] names.
pub type Member<F> = <F as Set>::Member;

/// Lookup in a [`Set`] by a borrowed form of its member, as [`MapLookup`](crate::MapLookup) is
/// for a map.
#[diagnostic::on_unimplemented(
  message = "`{Self}` cannot be searched by a `&{Q}`",
  label = "this set's members cannot be compared with a `{Q}`",
  note = "a `HashSet<T>` is searched by `&Q` when `T: Borrow<Q>` and `Q: Eq + Hash`, a `BTreeSet<T>` when `T: Borrow<Q>` and `Q: Ord`, and an `IndexSet<T>` when `Q: Hash + Equivalent<T>`"
)]
pub trait SetLookup<Q: ?Sized>: Set {
  /// Returns whether the set holds `member`.
  fn contains(&self, member: &Q) -> bool;

  /// Removes `member`, and returns whether the set held it. A set with an order keeps the order
  /// of the rest.
  fn remove(&mut self, member: &Q) -> bool;
}

// `Type::method` names the inherent method, which wins over a trait method of the same name, and
// `<Type as Extend<_>>::extend` is the one `Extend` impl.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
impl<T, S> Set for HashSet<T, S>
where
  T: Eq + Hash,
  S: BuildHasher,
{
  type Member = T;

  fn len(&self) -> usize {
    HashSet::<T, S>::len(self)
  }

  fn is_empty(&self) -> bool {
    HashSet::<T, S>::is_empty(self)
  }

  fn insert(&mut self, member: T) -> bool {
    HashSet::<T, S>::insert(self, member)
  }

  fn retain<P: FnMut(&T) -> bool>(&mut self, pred: P) {
    HashSet::<T, S>::retain(self, pred)
  }

  fn clear(&mut self) {
    HashSet::<T, S>::clear(self)
  }

  fn extend_from<I: IntoIterator<Item = T>>(&mut self, iter: I) {
    <HashSet<T, S> as Extend<T>>::extend(self, iter)
  }

  fn reserve(&mut self, additional: usize) {
    HashSet::<T, S>::reserve(self, additional)
  }
}

#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
impl<T, S, Q> SetLookup<Q> for HashSet<T, S>
where
  T: Eq + Hash + Borrow<Q>,
  Q: ?Sized + Eq + Hash,
  S: BuildHasher,
{
  fn contains(&self, member: &Q) -> bool {
    HashSet::<T, S>::contains(self, member)
  }

  fn remove(&mut self, member: &Q) -> bool {
    HashSet::<T, S>::remove(self, member)
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl<T> Set for BTreeSet<T>
where
  T: Ord,
{
  type Member = T;

  fn len(&self) -> usize {
    BTreeSet::<T>::len(self)
  }

  fn is_empty(&self) -> bool {
    BTreeSet::<T>::is_empty(self)
  }

  fn insert(&mut self, member: T) -> bool {
    BTreeSet::<T>::insert(self, member)
  }

  fn retain<P: FnMut(&T) -> bool>(&mut self, pred: P) {
    BTreeSet::<T>::retain(self, pred)
  }

  fn clear(&mut self) {
    BTreeSet::<T>::clear(self)
  }

  fn extend_from<I: IntoIterator<Item = T>>(&mut self, iter: I) {
    <BTreeSet<T> as Extend<T>>::extend(self, iter)
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl<T, Q> SetLookup<Q> for BTreeSet<T>
where
  T: Ord + Borrow<Q>,
  Q: ?Sized + Ord,
{
  fn contains(&self, member: &Q) -> bool {
    BTreeSet::<T>::contains(self, member)
  }

  fn remove(&mut self, member: &Q) -> bool {
    BTreeSet::<T>::remove(self, member)
  }
}

// `IndexSet::remove` is deprecated, for it reorders the rest in silence. `remove` here is
// `shift_remove`, which keeps the order a user picks an `IndexSet` for.
#[cfg(feature = "indexmap_2")]
#[cfg_attr(docsrs, doc(cfg(feature = "indexmap_2")))]
impl<T, S> Set for IndexSet<T, S>
where
  T: Hash + Eq,
  S: BuildHasher,
{
  type Member = T;

  fn len(&self) -> usize {
    IndexSet::<T, S>::len(self)
  }

  fn is_empty(&self) -> bool {
    IndexSet::<T, S>::is_empty(self)
  }

  fn insert(&mut self, member: T) -> bool {
    IndexSet::<T, S>::insert(self, member)
  }

  fn retain<P: FnMut(&T) -> bool>(&mut self, pred: P) {
    IndexSet::<T, S>::retain(self, pred)
  }

  fn clear(&mut self) {
    IndexSet::<T, S>::clear(self)
  }

  fn extend_from<I: IntoIterator<Item = T>>(&mut self, iter: I) {
    <IndexSet<T, S> as Extend<T>>::extend(self, iter)
  }

  fn reserve(&mut self, additional: usize) {
    IndexSet::<T, S>::reserve(self, additional)
  }
}

#[cfg(feature = "indexmap_2")]
#[cfg_attr(docsrs, doc(cfg(feature = "indexmap_2")))]
impl<T, S, Q> SetLookup<Q> for IndexSet<T, S>
where
  T: Hash + Eq,
  Q: ?Sized + Hash + Equivalent<T>,
  S: BuildHasher,
{
  fn contains(&self, member: &Q) -> bool {
    IndexSet::<T, S>::contains(self, member)
  }

  /// Removes `member`, and returns whether the set held it, through `IndexSet::shift_remove`:
  /// the rest keep their order, at O(n).
  ///
  /// The O(1) form is `IndexSet::swap_remove`, which moves the last member into the removed one's
  /// place. A generated field reaches it through its storage, `x_ref_mut().swap_remove(&member)`.
  fn remove(&mut self, member: &Q) -> bool {
    IndexSet::<T, S>::shift_remove(self, member)
  }
}

#[cfg(test)]
mod tests;
