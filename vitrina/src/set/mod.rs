//! The `Set`, `SetLookup` and `OptionalSet` traits, the set shape, and their impls for `HashSet`,
//! `BTreeSet`, `IndexSet` and `Option<C>`.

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

/// The set shape: distinct members, for the method families of the `set` word.
///
/// It is implemented for `HashSet<T, S>` (std), `BTreeSet<T>` (alloc), `IndexSet<T, S>`
/// (feature `indexmap_2`), each where the set can hold a member, and for `Option<C>` where
/// `C: Set + Default`. A lookup by a borrowed member is [`SetLookup`]'s.
///
/// On `Option<C>`, `None` reads as empty (`len` is 0, `is_empty` is `true`, lookups return
/// `false`), in-place edits (`retain`, `clear`, `reserve`, `remove`) do nothing on `None` without
/// creating a set (`clear` turns `Some(s)` into `Some(empty)` while keeping `None` as `None`),
/// and writes that add (`insert`, `extend_from`) initialize with `C::default()` first.
///
/// After 1.0, `Set` grows only by provided methods.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `vitrina::Set`",
  label = "this type is not a set that can hold a member",
  note = "`set` is written on a field whose type has no `Set` impl: remove the word, or implement `vitrina::Set` for the type; to generate `set_x`, write `setter`",
  note = "vitrina implements it for `HashSet<T, S>` when `T: Eq + Hash` and `S: BuildHasher`, for `BTreeSet<T>` when `T: Ord`, for `IndexSet<T, S>` (feature `indexmap_2`) as for `HashSet`, and for `Option<C>` when `C: Set + Default`"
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

fn empty_set<C: Set + Default>() -> C {
  let mut inner = C::default();
  <C as Set>::clear(&mut inner);
  inner
}

impl<C: Set + Default> Set for Option<C> {
  type Member = C::Member;

  fn len(&self) -> usize {
    Option::map_or(Option::as_ref(self), 0, <C as Set>::len)
  }

  fn is_empty(&self) -> bool {
    Option::is_none_or(Option::as_ref(self), <C as Set>::is_empty)
  }

  fn insert(&mut self, member: C::Member) -> bool {
    match self {
      Some(inner) => <C as Set>::insert(inner, member),
      None => {
        let mut inner = empty_set::<C>();
        let inserted = <C as Set>::insert(&mut inner, member);
        *self = Some(inner);
        inserted
      }
    }
  }

  fn retain<P: FnMut(&C::Member) -> bool>(&mut self, pred: P) {
    if let Some(inner) = self {
      <C as Set>::retain(inner, pred);
    }
  }

  fn clear(&mut self) {
    if let Some(inner) = self {
      <C as Set>::clear(inner);
    }
  }

  fn extend_from<I: IntoIterator<Item = C::Member>>(&mut self, iter: I) {
    match self {
      Some(inner) => <C as Set>::extend_from(inner, iter),
      None => {
        let mut inner = empty_set::<C>();
        <C as Set>::extend_from(&mut inner, iter);
        *self = Some(inner);
      }
    }
  }

  fn reserve(&mut self, additional: usize) {
    if let Some(inner) = self {
      <C as Set>::reserve(inner, additional);
    }
  }
}

impl<C, Q> SetLookup<Q> for Option<C>
where
  C: SetLookup<Q> + Default,
  Q: ?Sized,
{
  fn contains(&self, member: &Q) -> bool {
    Option::is_some_and(Option::as_ref(self), |inner| {
      <C as SetLookup<Q>>::contains(inner, member)
    })
  }

  fn remove(&mut self, member: &Q) -> bool {
    Option::is_some_and(Option::as_mut(self), |inner| {
      <C as SetLookup<Q>>::remove(inner, member)
    })
  }
}

/// Accessors exclusive to an optional [`Set`], for the rows of the `optional(set)` table.
///
/// Implemented for `Option<C>` whenever `C: Set`. Every operation is an associated function taking
/// `this: &Self` or `this: &mut Self` built on [`as_option`](Self::as_option) and
/// [`as_option_mut`](Self::as_option_mut), so generated `optional(set)` rows forward to a single
/// UFCS call, absent (`None`) stays distinct from present-and-empty (`Some(empty)`), and importing
/// this trait never changes dot-method resolution on `Option<C>` or `&Option<C>` (including when
/// `C: Copy`).
///
/// Set members cannot be mutated in place without breaking hashing or ordering invariants, so
/// `map_each` is omitted; [`map_into`](Self::map_into) transforms every `&Member` into any target
/// collection `B: FromIterator<U>` while preserving `None` vs `Some`, and
/// [`map_mut`](Self::map_mut) provides whole-set mutable access. Unlike
/// [`OptionalSequence`](crate::OptionalSequence), a set has no static empty slice, so `or_empty`
/// is omitted and [`as_deref`](Self::as_deref) returns `Option<&Self::Collection>`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `vitrina::OptionalSet`",
  label = "this type is not an optional set",
  note = "`optional(set)` is written on a field whose type has no `OptionalSet` impl: use `Option<C>` where `C: Set`, or implement `vitrina::OptionalSet` for the type"
)]
pub trait OptionalSet {
  /// The member type of [`Collection`](Self::Collection).
  type Member;

  /// The underlying [`Set`] inside the `Option`.
  type Collection: Set<Member = Self::Member>;

  /// Borrows the inner set, if present.
  fn as_option(this: &Self) -> Option<&Self::Collection>;

  /// Borrows the enclosing `Option` mutably.
  fn as_option_mut(this: &mut Self) -> &mut Option<Self::Collection>;

  /// Applies `f` to a shared reference to the inner set if present, returning `None` when absent.
  fn map<'a, R, F>(this: &'a Self, f: F) -> Option<R>
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map(Self::as_option(this), f)
  }

  /// Applies `f` to a shared reference to the inner set if present, or returns `default`.
  fn map_or<'a, R, F>(this: &'a Self, default: R, f: F) -> R
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map_or(Self::as_option(this), default, f)
  }

  /// Applies `f` to a shared reference to the inner set if present, or computes a fallback with
  /// `default`.
  fn map_or_else<'a, R, D, F>(this: &'a Self, default: D, f: F) -> R
  where
    Self::Collection: 'a,
    D: FnOnce() -> R,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map_or_else(Self::as_option(this), default, f)
  }

  /// Returns `true` if the set is present and satisfies `f`, or `false` when absent.
  fn is_some_and<'a, F>(this: &'a Self, f: F) -> bool
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> bool,
  {
    Option::is_some_and(Self::as_option(this), f)
  }

  /// Returns `true` if the set is absent or satisfies `f`.
  fn is_none_or<'a, F>(this: &'a Self, f: F) -> bool
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> bool,
  {
    Option::is_none_or(Self::as_option(this), f)
  }

  /// Applies `f` to a mutable reference to the inner set if present, and does nothing on `None`
  /// without creating a set.
  fn map_mut<'a, R, F>(this: &'a mut Self, f: F) -> Option<R>
  where
    Self::Collection: 'a,
    F: FnOnce(&'a mut Self::Collection) -> R,
  {
    Option::map(Option::as_mut(Self::as_option_mut(this)), f)
  }

  /// Maps every `&Member` of the inner set with `f` and collects into `B`, preserving presence:
  /// `None` stays `None` and `Some(s)` becomes `Some(s.into_iter().map(f).collect())`.
  fn map_into<'a, B, U, F>(this: &'a Self, f: F) -> Option<B>
  where
    Self::Collection: 'a,
    Self::Member: 'a,
    &'a Self::Collection: IntoIterator<Item = &'a Self::Member>,
    F: FnMut(&'a Self::Member) -> U,
    B: FromIterator<U>,
  {
    Option::map(Self::as_option(this), |collection| {
      collection.into_iter().map(f).collect()
    })
  }

  /// Borrows the inner set if present, or returns `None`.
  fn as_deref(this: &Self) -> Option<&Self::Collection> {
    Self::as_option(this)
  }

  /// Mutably borrows the inner set if present, or returns `None` without creating one.
  fn as_deref_mut(this: &mut Self) -> Option<&mut Self::Collection> {
    Option::as_mut(Self::as_option_mut(this))
  }

  /// Inserts `Self::Collection::default()` if absent, and returns a mutable reference to the inner
  /// set.
  fn or_insert_default(this: &mut Self) -> &mut Self::Collection
  where
    Self::Collection: Default,
  {
    Option::get_or_insert_with(Self::as_option_mut(this), Self::Collection::default)
  }

  /// Inserts the set computed by `f` if absent, and returns a mutable reference to it.
  fn or_insert_with<F>(this: &mut Self, f: F) -> &mut Self::Collection
  where
    F: FnOnce() -> Self::Collection,
  {
    Option::get_or_insert_with(Self::as_option_mut(this), f)
  }

  /// Returns `true` if the set is absent or contains no members.
  fn is_none_or_empty(this: &Self) -> bool {
    Option::is_none_or(Self::as_option(this), <Self::Collection as Set>::is_empty)
  }

  /// Replaces the inner set with `new`, returning the previous `Option`.
  fn replace(this: &mut Self, new: Self::Collection) -> Option<Self::Collection> {
    Option::replace(Self::as_option_mut(this), new)
  }

  /// Sets the value to `None`, dropping any present set.
  fn set_none(this: &mut Self) {
    *Self::as_option_mut(this) = None;
  }
}

/// The member type of an [`OptionalSet`]'s inner [`Set`].
pub type OptionalMember<F> = <F as OptionalSet>::Member;

impl<C: Set> OptionalSet for Option<C> {
  type Member = C::Member;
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
