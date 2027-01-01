//! The `Mapping`, `MapLookup` and `OptionalMapping` traits, the map shape, and their impls for
//! `HashMap`, `BTreeMap`, `IndexMap` and `Option<C>`.

// Every impl forwards to an inherent method by a path, and a path to a method the type does not
// have resolves to the trait method being written: the impl then calls itself. rustc only warns
// about that by default.
#![deny(unconditional_recursion)]

#[cfg(any(feature = "std", feature = "alloc"))]
use core::borrow::Borrow;
#[cfg(any(feature = "std", feature = "indexmap_2"))]
use core::hash::{BuildHasher, Hash};
#[cfg(any(feature = "std", feature = "alloc"))]
use std::collections::BTreeMap;
#[cfg(feature = "std")]
use std::collections::HashMap;

#[cfg(feature = "indexmap_2")]
use indexmap_2::{Equivalent, IndexMap};

/// The map shape: entries, each a key with one value, for the method families of the `map` word.
///
/// It is implemented for `HashMap<K, V, S>` (std), `BTreeMap<K, V>` (alloc), `IndexMap<K, V, S>`
/// (feature `indexmap_2`), each where the map can hold an entry (a key that its map can hash or
/// order), and for `Option<C>` where `C: Mapping + Default`. The generated methods of a `map`
/// field call it by path. A lookup by a borrowed key is [`MapLookup`]'s.
///
/// On `Option<C>`, `None` reads as empty (`len` is 0, `is_empty` is `true`, lookups return
/// `None`/`false`), in-place edits (`retain`, `clear`, `reserve`, `get_mut`, `remove`) do nothing
/// on `None` without creating a map (`clear` turns `Some(m)` into `Some(empty)` while keeping
/// `None` as `None`), and writes that add (`insert`, `extend_from`) initialize with `C::default()`
/// first.
///
/// After 1.0, `Mapping` grows only by provided methods.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `vitrina::Mapping`",
  label = "this type is not a map that can hold an entry",
  note = "`map` is written on a field whose type has no `Mapping` impl: remove the word, or implement `vitrina::Mapping` for the type",
  note = "vitrina implements it for `HashMap<K, V, S>` when `K: Eq + Hash` and `S: BuildHasher`, for `BTreeMap<K, V>` when `K: Ord`, for `IndexMap<K, V, S>` (feature `indexmap_2`) as for `HashMap`, and for `Option<C>` when `C: Mapping + Default`"
)]
pub trait Mapping {
  /// The type of a key.
  type Key;

  /// The type of a value.
  type Value;

  /// Returns the number of entries.
  fn len(&self) -> usize;

  /// Returns whether the map has no entry.
  fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// Inserts `value` under `key`, and returns the value it replaces, if any. A map with an
  /// order keeps a present key in its place.
  fn insert(&mut self, key: Self::Key, value: Self::Value) -> Option<Self::Value>;

  /// Keeps the entries for which `pred` is true, and drops the rest. A map with an order keeps it.
  fn retain<P: FnMut(&Self::Key, &mut Self::Value) -> bool>(&mut self, pred: P);

  /// Removes every entry, as the map's own `clear` does.
  fn clear(&mut self);

  /// Inserts every entry of `iter`, in order: a later entry replaces an earlier one with an equal
  /// key. The provided body is one `insert` per entry. vitrina's impls use the map's own `Extend`.
  ///
  /// It is not named `extend`, for the reason `Sequence::extend_from` is not: a trait method of
  /// that name in scope makes every `map.extend(..)` ambiguous with `Extend::extend`.
  fn extend_from<I: IntoIterator<Item = (Self::Key, Self::Value)>>(&mut self, iter: I) {
    for (key, value) in iter {
      self.insert(key, value);
    }
  }

  /// Reserves capacity for at least `additional` more entries to be inserted.
  ///
  /// This is an advisory hint, never a correctness requirement: a caller must not rely on a
  /// specific post-call capacity, and a map that does not pre-allocate (such as a tree map) may
  /// leave it as a no-op. The provided body does nothing.
  ///
  /// `HashMap` (std) and `IndexMap` (feature `indexmap_2`) override it with their own `reserve`.
  /// `BTreeMap` keeps the default no-op.
  ///
  /// # Panics
  ///
  /// Implementations that allocate (such as `HashMap` and `IndexMap`) may panic when the new
  /// capacity overflows `usize` or exceeds `isize::MAX` bytes, as their inherent `reserve` does.
  /// Callers reading an untrusted length should bound `additional` before calling this method.
  fn reserve(&mut self, additional: usize) {
    let _ = additional;
  }
}

/// The type of a key that [`Mapping`] names.
pub type Key<F> = <F as Mapping>::Key;

/// The type of a value that [`Mapping`] names.
pub type Value<F> = <F as Mapping>::Value;

/// Lookup in a [`Mapping`] by a borrowed form of its key: `&str` for a `String` key, or the key
/// itself.
///
/// Each impl states the bound its map's own lookup needs, so the trait asks no bound of `Q`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` cannot be searched by a `&{Q}`",
  label = "this map's keys cannot be compared with a `{Q}`",
  note = "a `HashMap<K, V>` is searched by `&Q` when `K: Borrow<Q>` and `Q: Eq + Hash`, a `BTreeMap<K, V>` when `K: Borrow<Q>` and `Q: Ord`, and an `IndexMap<K, V>` when `Q: Hash + Equivalent<K>`: pass `&key`, or a form the key borrows as, such as `&str` for a `String` key"
)]
pub trait MapLookup<Q: ?Sized>: Mapping {
  /// Returns the value under `key`, if any.
  fn get(&self, key: &Q) -> Option<&Self::Value>;

  /// Returns the value under `key`, mutably, if any.
  fn get_mut(&mut self, key: &Q) -> Option<&mut Self::Value>;

  /// Returns whether the map has an entry under `key`.
  fn contains_key(&self, key: &Q) -> bool;

  /// Removes the entry under `key`, and returns its value. A map with an order keeps the order of
  /// the rest.
  fn remove(&mut self, key: &Q) -> Option<Self::Value>;
}

// `Type::method` names the inherent method, which wins over a trait method of the same name, and
// `<Type as Extend<_>>::extend` is the one `Extend` impl.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
impl<K, V, S> Mapping for HashMap<K, V, S>
where
  K: Eq + Hash,
  S: BuildHasher,
{
  type Key = K;
  type Value = V;

  fn len(&self) -> usize {
    HashMap::<K, V, S>::len(self)
  }

  fn is_empty(&self) -> bool {
    HashMap::<K, V, S>::is_empty(self)
  }

  fn insert(&mut self, key: K, value: V) -> Option<V> {
    HashMap::<K, V, S>::insert(self, key, value)
  }

  fn retain<P: FnMut(&K, &mut V) -> bool>(&mut self, pred: P) {
    HashMap::<K, V, S>::retain(self, pred)
  }

  fn clear(&mut self) {
    HashMap::<K, V, S>::clear(self)
  }

  fn extend_from<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) {
    <HashMap<K, V, S> as Extend<(K, V)>>::extend(self, iter)
  }

  fn reserve(&mut self, additional: usize) {
    HashMap::<K, V, S>::reserve(self, additional)
  }
}

#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
impl<K, V, S, Q> MapLookup<Q> for HashMap<K, V, S>
where
  K: Eq + Hash + Borrow<Q>,
  Q: ?Sized + Eq + Hash,
  S: BuildHasher,
{
  fn get(&self, key: &Q) -> Option<&V> {
    HashMap::<K, V, S>::get(self, key)
  }

  fn get_mut(&mut self, key: &Q) -> Option<&mut V> {
    HashMap::<K, V, S>::get_mut(self, key)
  }

  fn contains_key(&self, key: &Q) -> bool {
    HashMap::<K, V, S>::contains_key(self, key)
  }

  fn remove(&mut self, key: &Q) -> Option<V> {
    HashMap::<K, V, S>::remove(self, key)
  }
}

/// A bare `Mapping` clause does not relate the types in a signature to the associated types. For
/// example, this hand-written method cannot prove that `K` is the key of the map:
///
/// ```compile_fail,E0308
/// use std::collections::BTreeMap;
///
/// pub struct Index<K, V> {
///   m: BTreeMap<K, V>,
/// }
///
/// impl<K, V> Index<K, V> {
///   pub fn m_insert(&mut self, key: K, value: V) -> Option<V>
///   where
///     BTreeMap<K, V>: vitrina::Mapping,
///   {
///     <BTreeMap<K, V> as vitrina::Mapping>::insert(&mut self.m, key, value)
///   }
/// }
/// ```
///
/// A bare lookup clause has the same limitation for its value, through the supertrait:
///
/// ```compile_fail,E0308
/// use std::collections::BTreeMap;
///
/// pub struct Index<K, V> {
///   m: BTreeMap<K, V>,
/// }
///
/// impl<K, V> Index<K, V> {
///   pub fn m_get<I: ?Sized>(&self, key: &I) -> Option<&V>
///   where
///     BTreeMap<K, V>: vitrina::MapLookup<I>,
///   {
///     <BTreeMap<K, V> as vitrina::MapLookup<I>>::get(&self.m, key)
///   }
/// }
/// ```
///
/// Generated rows relate each stated type to the corresponding associated type through a
/// context-dependent witness, so the required equality is checked by rustc.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl<K, V> Mapping for BTreeMap<K, V>
where
  K: Ord,
{
  type Key = K;
  type Value = V;

  fn len(&self) -> usize {
    BTreeMap::<K, V>::len(self)
  }

  fn is_empty(&self) -> bool {
    BTreeMap::<K, V>::is_empty(self)
  }

  fn insert(&mut self, key: K, value: V) -> Option<V> {
    BTreeMap::<K, V>::insert(self, key, value)
  }

  fn retain<P: FnMut(&K, &mut V) -> bool>(&mut self, pred: P) {
    BTreeMap::<K, V>::retain(self, pred)
  }

  fn clear(&mut self) {
    BTreeMap::<K, V>::clear(self)
  }

  fn extend_from<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) {
    <BTreeMap<K, V> as Extend<(K, V)>>::extend(self, iter)
  }
}

/// The borrowed form's bound is checked where a lookup is called: a form the key does not borrow
/// as refuses the call, and never the method.
///
/// ```compile_fail,E0277
/// use std::collections::BTreeMap;
///
/// pub struct Doc {
///   ranks: BTreeMap<String, u32>,
/// }
///
/// impl Doc {
///   pub fn get_rank<I: ?Sized>(&self, key: &I) -> Option<&u32>
///   where
///     BTreeMap<String, u32>: vitrina::MapLookup<I>,
///   {
///     <BTreeMap<String, u32> as vitrina::MapLookup<I>>::get(&self.ranks, key)
///   }
/// }
///
/// let doc = Doc { ranks: BTreeMap::new() };
/// let _ = doc.get_rank(&1u64);
/// ```
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl<K, V, Q> MapLookup<Q> for BTreeMap<K, V>
where
  K: Ord + Borrow<Q>,
  Q: ?Sized + Ord,
{
  fn get(&self, key: &Q) -> Option<&V> {
    BTreeMap::<K, V>::get(self, key)
  }

  fn get_mut(&mut self, key: &Q) -> Option<&mut V> {
    BTreeMap::<K, V>::get_mut(self, key)
  }

  fn contains_key(&self, key: &Q) -> bool {
    BTreeMap::<K, V>::contains_key(self, key)
  }

  fn remove(&mut self, key: &Q) -> Option<V> {
    BTreeMap::<K, V>::remove(self, key)
  }
}

// `IndexMap::remove` is deprecated, for it reorders the rest in silence. `remove` here is
// `shift_remove`, which keeps the order a user picks an `IndexMap` for.
#[cfg(feature = "indexmap_2")]
#[cfg_attr(docsrs, doc(cfg(feature = "indexmap_2")))]
impl<K, V, S> Mapping for IndexMap<K, V, S>
where
  K: Hash + Eq,
  S: BuildHasher,
{
  type Key = K;
  type Value = V;

  fn len(&self) -> usize {
    IndexMap::<K, V, S>::len(self)
  }

  fn is_empty(&self) -> bool {
    IndexMap::<K, V, S>::is_empty(self)
  }

  fn insert(&mut self, key: K, value: V) -> Option<V> {
    IndexMap::<K, V, S>::insert(self, key, value)
  }

  fn retain<P: FnMut(&K, &mut V) -> bool>(&mut self, pred: P) {
    IndexMap::<K, V, S>::retain(self, pred)
  }

  fn clear(&mut self) {
    IndexMap::<K, V, S>::clear(self)
  }

  fn extend_from<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) {
    <IndexMap<K, V, S> as Extend<(K, V)>>::extend(self, iter)
  }

  fn reserve(&mut self, additional: usize) {
    IndexMap::<K, V, S>::reserve(self, additional)
  }
}

#[cfg(feature = "indexmap_2")]
#[cfg_attr(docsrs, doc(cfg(feature = "indexmap_2")))]
impl<K, V, S, Q> MapLookup<Q> for IndexMap<K, V, S>
where
  K: Hash + Eq,
  Q: ?Sized + Hash + Equivalent<K>,
  S: BuildHasher,
{
  fn get(&self, key: &Q) -> Option<&V> {
    IndexMap::<K, V, S>::get(self, key)
  }

  fn get_mut(&mut self, key: &Q) -> Option<&mut V> {
    IndexMap::<K, V, S>::get_mut(self, key)
  }

  fn contains_key(&self, key: &Q) -> bool {
    IndexMap::<K, V, S>::contains_key(self, key)
  }

  /// Removes the entry under `key`, and returns its value, through `IndexMap::shift_remove`: the
  /// rest keep their order, at O(n).
  ///
  /// The O(1) form is `IndexMap::swap_remove`, which moves the last entry into the removed one's
  /// place. A generated field reaches it through its storage, `x_ref_mut().swap_remove(&key)`.
  fn remove(&mut self, key: &Q) -> Option<V> {
    IndexMap::<K, V, S>::shift_remove(self, key)
  }
}

fn empty_mapping<C: Mapping + Default>() -> C {
  let mut inner = C::default();
  <C as Mapping>::clear(&mut inner);
  inner
}

impl<C: Mapping + Default> Mapping for Option<C> {
  type Key = C::Key;
  type Value = C::Value;

  fn len(&self) -> usize {
    Option::map_or(Option::as_ref(self), 0, <C as Mapping>::len)
  }

  fn is_empty(&self) -> bool {
    Option::is_none_or(Option::as_ref(self), <C as Mapping>::is_empty)
  }

  fn insert(&mut self, key: C::Key, value: C::Value) -> Option<C::Value> {
    match self {
      Some(inner) => <C as Mapping>::insert(inner, key, value),
      None => {
        let mut inner = empty_mapping::<C>();
        let previous = <C as Mapping>::insert(&mut inner, key, value);
        *self = Some(inner);
        previous
      }
    }
  }

  fn retain<P: FnMut(&C::Key, &mut C::Value) -> bool>(&mut self, pred: P) {
    if let Some(inner) = self {
      <C as Mapping>::retain(inner, pred);
    }
  }

  fn clear(&mut self) {
    if let Some(inner) = self {
      <C as Mapping>::clear(inner);
    }
  }

  fn extend_from<I: IntoIterator<Item = (C::Key, C::Value)>>(&mut self, iter: I) {
    match self {
      Some(inner) => <C as Mapping>::extend_from(inner, iter),
      None => {
        let mut inner = empty_mapping::<C>();
        <C as Mapping>::extend_from(&mut inner, iter);
        *self = Some(inner);
      }
    }
  }

  fn reserve(&mut self, additional: usize) {
    if let Some(inner) = self {
      <C as Mapping>::reserve(inner, additional);
    }
  }
}

impl<C, Q> MapLookup<Q> for Option<C>
where
  C: MapLookup<Q> + Default,
  Q: ?Sized,
{
  fn get(&self, key: &Q) -> Option<&C::Value> {
    Option::and_then(Option::as_ref(self), |inner| {
      <C as MapLookup<Q>>::get(inner, key)
    })
  }

  fn get_mut(&mut self, key: &Q) -> Option<&mut C::Value> {
    Option::and_then(Option::as_mut(self), |inner| {
      <C as MapLookup<Q>>::get_mut(inner, key)
    })
  }

  fn contains_key(&self, key: &Q) -> bool {
    Option::is_some_and(Option::as_ref(self), |inner| {
      <C as MapLookup<Q>>::contains_key(inner, key)
    })
  }

  fn remove(&mut self, key: &Q) -> Option<C::Value> {
    Option::and_then(Option::as_mut(self), |inner| {
      <C as MapLookup<Q>>::remove(inner, key)
    })
  }
}

/// Accessors exclusive to an optional [`Mapping`], for the rows of the `optional(map)` table.
///
/// Implemented for `Option<C>` whenever `C: Mapping`. Every operation is an associated function
/// taking `this: &Self` or `this: &mut Self` built on [`as_option`](Self::as_option) and
/// [`as_option_mut`](Self::as_option_mut), so generated `optional(map)` rows forward to a single UFCS
/// call, absent (`None`) stays distinct from present-and-empty (`Some(empty)`), and importing this
/// trait never changes dot-method resolution on `Option<C>` or `&Option<C>` (including when `C:
/// Copy`).
///
/// Element-wise transforms operate over keyed values: [`map_each`](Self::map_each) passes
/// `(&Key, &mut Value)` in place (keeping keys immutable so hashing and ordering invariants
/// hold), and [`map_into`](Self::map_into) passes `(&Key, &Value)` and collects into any `B`
/// implementing `FromIterator`, preserving `None` vs `Some`. Unlike
/// [`OptionalSequence`](crate::OptionalSequence), a map has no static empty slice, so `or_empty`
/// is omitted and [`as_deref`](Self::as_deref) returns `Option<&Self::Collection>`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `vitrina::OptionalMapping`",
  label = "this type is not an optional map",
  note = "`optional(map)` is written on a field whose type has no `OptionalMapping` impl: use `Option<C>` where `C: Mapping`, or implement `vitrina::OptionalMapping` for the type"
)]
pub trait OptionalMapping {
  /// The key type of [`Collection`](Self::Collection).
  type Key;

  /// The value type of [`Collection`](Self::Collection).
  type Value;

  /// The underlying [`Mapping`] inside the `Option`.
  type Collection: Mapping<Key = Self::Key, Value = Self::Value>;

  /// Borrows the inner map, if present.
  fn as_option(this: &Self) -> Option<&Self::Collection>;

  /// Borrows the enclosing `Option` mutably.
  fn as_option_mut(this: &mut Self) -> &mut Option<Self::Collection>;

  /// Applies `f` to a shared reference to the inner map if present, returning `None` when absent.
  fn map<'a, R, F>(this: &'a Self, f: F) -> Option<R>
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map(Self::as_option(this), f)
  }

  /// Applies `f` to a shared reference to the inner map if present, or returns `default`.
  fn map_or<'a, R, F>(this: &'a Self, default: R, f: F) -> R
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map_or(Self::as_option(this), default, f)
  }

  /// Applies `f` to a shared reference to the inner map if present, or computes a fallback with
  /// `default`.
  fn map_or_else<'a, R, D, F>(this: &'a Self, default: D, f: F) -> R
  where
    Self::Collection: 'a,
    D: FnOnce() -> R,
    F: FnOnce(&'a Self::Collection) -> R,
  {
    Option::map_or_else(Self::as_option(this), default, f)
  }

  /// Returns `true` if the map is present and satisfies `f`, or `false` when absent.
  fn is_some_and<'a, F>(this: &'a Self, f: F) -> bool
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> bool,
  {
    Option::is_some_and(Self::as_option(this), f)
  }

  /// Returns `true` if the map is absent or satisfies `f`.
  fn is_none_or<'a, F>(this: &'a Self, f: F) -> bool
  where
    Self::Collection: 'a,
    F: FnOnce(&'a Self::Collection) -> bool,
  {
    Option::is_none_or(Self::as_option(this), f)
  }

  /// Applies `f` to a mutable reference to the inner map if present, and does nothing on `None`
  /// without creating a map.
  fn map_mut<'a, R, F>(this: &'a mut Self, f: F) -> Option<R>
  where
    Self::Collection: 'a,
    F: FnOnce(&'a mut Self::Collection) -> R,
  {
    Option::map(Option::as_mut(Self::as_option_mut(this)), f)
  }

  /// Edits every value of the inner map in place with `f(key, value)`, and does nothing on `None`
  /// without creating a map.
  fn map_each<F>(this: &mut Self, mut f: F)
  where
    F: FnMut(&Self::Key, &mut Self::Value),
  {
    if let Some(collection) = Option::as_mut(Self::as_option_mut(this)) {
      <Self::Collection as Mapping>::retain(collection, |key, value| {
        f(key, value);
        true
      });
    }
  }

  /// Maps every `(&Key, &Value)` entry of the inner map with `f` and collects into `B`, preserving
  /// presence: `None` stays `None` and `Some(m)` becomes `Some(m.into_iter().map(|(k, v)| f(k, v)).collect())`.
  fn map_into<'a, B, U, F>(this: &'a Self, mut f: F) -> Option<B>
  where
    Self::Collection: 'a,
    Self::Key: 'a,
    Self::Value: 'a,
    &'a Self::Collection: IntoIterator<Item = (&'a Self::Key, &'a Self::Value)>,
    F: FnMut(&'a Self::Key, &'a Self::Value) -> U,
    B: FromIterator<U>,
  {
    Option::map(Self::as_option(this), |collection| {
      collection
        .into_iter()
        .map(|(key, value)| f(key, value))
        .collect()
    })
  }

  /// Borrows the inner map if present, or returns `None`.
  fn as_deref(this: &Self) -> Option<&Self::Collection> {
    Self::as_option(this)
  }

  /// Mutably borrows the inner map if present, or returns `None` without creating one.
  fn as_deref_mut(this: &mut Self) -> Option<&mut Self::Collection> {
    Option::as_mut(Self::as_option_mut(this))
  }

  /// Inserts `Self::Collection::default()` if absent, and returns a mutable reference to the inner
  /// map.
  fn or_insert_default(this: &mut Self) -> &mut Self::Collection
  where
    Self::Collection: Default,
  {
    Option::get_or_insert_with(Self::as_option_mut(this), Self::Collection::default)
  }

  /// Inserts the map computed by `f` if absent, and returns a mutable reference to it.
  fn or_insert_with<F>(this: &mut Self, f: F) -> &mut Self::Collection
  where
    F: FnOnce() -> Self::Collection,
  {
    Option::get_or_insert_with(Self::as_option_mut(this), f)
  }

  /// Returns `true` if the map is absent or contains no entries.
  fn is_none_or_empty(this: &Self) -> bool {
    Option::is_none_or(
      Self::as_option(this),
      <Self::Collection as Mapping>::is_empty,
    )
  }

  /// Replaces the inner map with `new`, returning the previous `Option`.
  fn replace(this: &mut Self, new: Self::Collection) -> Option<Self::Collection> {
    Option::replace(Self::as_option_mut(this), new)
  }

  /// Sets the value to `None`, dropping any present map.
  fn set_none(this: &mut Self) {
    *Self::as_option_mut(this) = None;
  }
}

/// The key type of an [`OptionalMapping`]'s inner [`Mapping`].
pub type OptionalKey<F> = <F as OptionalMapping>::Key;

/// The value type of an [`OptionalMapping`]'s inner [`Mapping`].
pub type OptionalValue<F> = <F as OptionalMapping>::Value;

impl<C: Mapping> OptionalMapping for Option<C> {
  type Key = C::Key;
  type Value = C::Value;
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
