//! The kinds of a layer, which [`Layer`](crate::Layer) names.
//!
//! A layer is one step from a type to what it holds: `Option<Vec<u8>>` is a [`Nullable`] layer
//! around a [`List`] layer around a `u8`. A macro sees only the spelling of a type, so an alias
//! hides its layers. [`Layer`](crate::Layer), [`Nested`](crate::Nested) and
//! [`Keyed`](crate::Keyed) answer from the type instead:
//!
//! ```
//! use vitrina::{Nested, layer};
//!
//! type Row = [u8; 2];
//!
//! fn list_of<I, L: Nested<Kind = layer::List, Inside = I>>() {}
//!
//! list_of::<u8, Row>();
//! ```
//!
//! # Decide the leaf before peeling a layer
//!
//! Some types are a layer and a leaf at once. `&str` peels to `str`, and a buffer of bytes is a
//! list of `u8`. A user of these traits first asks whether the type, or a label on the field, says
//! that it is a leaf, and peels a layer only if it does not.
//!
//! # Names
//!
//! Write a kind with its module, as `layer::Set`: [`Set`](trait@crate::Set) at the crate's root is
//! the trait of a set's methods.

mod sealed {
  pub trait Sealed {}
}

/// The kind of a layer.
///
/// Sealed: the five types of this module implement it, and no other type can.
pub trait Kind: sealed::Sealed + 'static {}

/// The kind of a type that holds a value or none: `Option<T>`.
pub enum Nullable {}

/// The kind of a type that holds values in a sequence: a slice, an array, a `Vec<T>`.
pub enum List {}

/// The kind of a type that holds distinct values: a `BTreeSet<T>`, a `HashSet<T, S>`.
pub enum Set {}

/// The kind of a type that holds a value for each of its keys: a `BTreeMap<K, V>`, a
/// `HashMap<K, V, S>`.
pub enum Map {}

/// The kind of a type that points to one value: a reference, a `Box<T>`, an `Rc<T>`, an `Arc<T>`.
pub enum Pointer {}

macro_rules! kinds {
  ($($kind:ident),+ $(,)?) => {
    $(
      impl sealed::Sealed for $kind {}
      impl Kind for $kind {}
    )+
  };
}

kinds!(Nullable, List, Set, Map, Pointer);
