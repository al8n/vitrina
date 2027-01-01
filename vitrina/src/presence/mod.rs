//! `Presence`, what an input says about one field, and its views.

#[cfg(feature = "serde_1")]
mod serde;

use core::ops::Deref;

use crate::{View, ViewMut, Viewable, ViewableMut};

/// What an input says about one field: nothing, null, or a value.
///
/// Under serde (feature `serde_1`), every field of this type takes this attribute:
///
/// ```text
/// #[serde(default, skip_serializing_if = "::vitrina::Presence::is_absent")]
/// ```
///
/// `default` reads a missing field as [`Absent`](Self::Absent), and `skip_serializing_if` leaves
/// an absent field out. Without the attribute, both are errors.
///
/// # Why not an `Option`
///
/// An input field can be absent, null, or have a value, and `Option<T>` holds two of the three.
/// When absent and null collapse, "leave the bio alone" becomes "clear the bio", and a filter that
/// asks for null becomes no filter at all.
///
/// ```
/// use vitrina::Presence;
///
/// fn apply(bio: &mut Option<u32>, input: Presence<u32>) {
///   match input {
///     Presence::Absent => {}
///     Presence::Null => *bio = None,
///     Presence::Value(value) => *bio = Some(value),
///   }
/// }
///
/// let mut bio = Some(1);
/// apply(&mut bio, Presence::Absent);
/// assert_eq!(bio, Some(1));
/// apply(&mut bio, Presence::Value(2));
/// assert_eq!(bio, Some(2));
/// apply(&mut bio, Presence::Null);
/// assert_eq!(bio, None);
/// ```
///
/// The enum is exhaustive, so that a reader decides all three cases. It is for inputs only: a
/// result says "not selected" by its own, partial type.
///
/// A member that has a default is a [`Given`](crate::Given).
///
/// # What it leaves out
///
/// Each of these would hide the two empty cases, or merge them:
///
/// - a conversion from `Option<T>`, whose `None` does not say whether the field was absent or
///   null, and a conversion into one;
/// - a comparison with `Option<T>`, which would have to pick one of the two;
/// - `Deref` and `IntoIterator`, which would pass by both.
///
/// It has no order either: `PartialOrd` and `Ord` are left out on purpose.
///
/// # `T` is the type without its null
///
/// `Presence::from(Some(1))` is a `Presence<Option<i32>>`, a value that holds an option, and never
/// a `Presence<i32>`. A `Presence<Option<T>>` has two nulls, [`Null`](Self::Null) and
/// `Value(None)`.
///
/// # Views
///
/// `Presence<T>` has the runtime views that `T` has, inside the same case: the view of a
/// `Presence<String>` is a `Presence<&str>`. It has no `const` view: a `const` getter takes
/// `get(by = ref, const)`.
///
/// # serde
///
/// The feature `serde_1` implements `Serialize` and `Deserialize`, where `T` has them.
///
#[cfg_attr(feature = "serde_1", doc = "```")]
#[cfg_attr(not(feature = "serde_1"), doc = "```ignore")]
/// use serde::{Deserialize, Serialize};
/// use vitrina::Presence;
///
/// #[derive(Serialize, Deserialize)]
/// struct Patch {
///   #[serde(default, skip_serializing_if = "::vitrina::Presence::is_absent")]
///   bio: Presence<String>,
/// }
///
/// let patch: Patch = serde_json::from_str("{}").unwrap();
/// assert_eq!(patch.bio, Presence::Absent);
/// assert_eq!(serde_json::to_string(&patch).unwrap(), "{}");
///
/// let patch: Patch = serde_json::from_str(r#"{"bio":null}"#).unwrap();
/// assert_eq!(patch.bio, Presence::Null);
/// assert_eq!(serde_json::to_string(&patch).unwrap(), r#"{"bio":null}"#);
/// ```
///
/// - **The shape** is a newtype struct named `Presence` around an optional value. Most formats
///   write a newtype struct as its content, so what they write is what they write for an
///   `Option<T>`.
/// - **A forgotten attribute is an error.** Without `default`, a missing field is serde's error
///   "missing field". Without `skip_serializing_if`, writing an absent field is an error that
///   names the attribute.
/// - **A format that is not self-describing** has no place for an absent field, and
///   `skip_serializing_if` must not be used with it.
/// - **A format without a null** drops one: TOML and URL-encoded forms leave a none out, so
///   `Null` returns as `Absent`.
/// - **`#[serde(flatten)]`** does not go on a field of this type: reading one is an error.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Presence<T> {
  /// The field was not written.
  #[default]
  Absent,
  /// The field was written as null.
  Null,
  /// The field has a value.
  Value(T),
}

impl<T> Presence<T> {
  /// Returns `true` when the field was not written.
  pub const fn is_absent(&self) -> bool {
    matches!(self, Self::Absent)
  }

  /// Returns `true` when the field was written as null.
  pub const fn is_null(&self) -> bool {
    matches!(self, Self::Null)
  }

  /// Returns `true` when the field has a value.
  pub const fn is_value(&self) -> bool {
    matches!(self, Self::Value(_))
  }

  /// Borrows the value.
  pub const fn as_ref(&self) -> Presence<&T> {
    match self {
      Self::Absent => Presence::Absent,
      Self::Null => Presence::Null,
      Self::Value(value) => Presence::Value(value),
    }
  }

  /// Borrows the value for mutation.
  pub const fn as_mut(&mut self) -> Presence<&mut T> {
    match self {
      Self::Absent => Presence::Absent,
      Self::Null => Presence::Null,
      Self::Value(value) => Presence::Value(value),
    }
  }

  /// Borrows what the value dereferences to: a `Presence<String>` as a `Presence<&str>`.
  pub fn as_deref(&self) -> Presence<&T::Target>
  where
    T: Deref,
  {
    match self {
      Self::Absent => Presence::Absent,
      Self::Null => Presence::Null,
      Self::Value(value) => Presence::Value(value.deref()),
    }
  }

  /// Applies `f` to the value. An absent field stays absent, and a null one stays null.
  pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Presence<U> {
    match self {
      Self::Absent => Presence::Absent,
      Self::Null => Presence::Null,
      Self::Value(value) => Presence::Value(f(value)),
    }
  }
}

impl<T> From<T> for Presence<T> {
  fn from(value: T) -> Self {
    Self::Value(value)
  }
}

impl<T: Viewable> Viewable for Presence<T> {
  type View<'a>
    = Presence<View<'a, T>>
  where
    Self: 'a;
  type Ref<'a>
    = Presence<&'a T>
  where
    Self: 'a;

  // A `match`, not `map(T::view)`, for the reason `Option<T>`'s impl gives.
  fn view(&self) -> <Self as Viewable>::View<'_> {
    match self {
      Self::Absent => Presence::Absent,
      Self::Null => Presence::Null,
      Self::Value(value) => Presence::Value(<T as Viewable>::view(value)),
    }
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self.as_ref()
  }
}

impl<T: ViewableMut> ViewableMut for Presence<T> {
  type ViewMut<'a>
    = Presence<ViewMut<'a, T>>
  where
    Self: 'a;
  type RefMut<'a>
    = Presence<&'a mut T>
  where
    Self: 'a;

  fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
    match self {
      Self::Absent => Presence::Absent,
      Self::Null => Presence::Null,
      Self::Value(value) => Presence::Value(<T as ViewableMut>::view_mut(value)),
    }
  }

  fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
    self.as_mut()
  }
}

/// What `Presence` must not have. Each case differs from the twin above it in one type, and only
/// the twin compiles.
///
/// A conversion from `Option<T>`:
///
/// ```
/// fn converts<A, B: From<A>>() {}
/// converts::<u8, vitrina::Presence<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn converts<A, B: From<A>>() {}
/// converts::<Option<u8>, vitrina::Presence<u8>>();
/// ```
///
/// A conversion into `Option<T>`:
///
/// ```
/// fn converts<A, B: From<A>>() {}
/// converts::<u8, Option<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn converts<A, B: From<A>>() {}
/// converts::<vitrina::Presence<u8>, Option<u8>>();
/// ```
///
/// `Deref`:
///
/// ```
/// fn derefs<T: core::ops::Deref>() {}
/// derefs::<&u8>();
/// ```
///
/// ```compile_fail,E0277
/// fn derefs<T: core::ops::Deref>() {}
/// derefs::<vitrina::Presence<u8>>();
/// ```
///
/// `IntoIterator`:
///
/// ```
/// fn iterates<T: IntoIterator>() {}
/// iterates::<Option<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn iterates<T: IntoIterator>() {}
/// iterates::<vitrina::Presence<u8>>();
/// ```
///
/// A comparison with `Option<T>`, from either side:
///
/// ```
/// fn compares<A: PartialEq<B>, B>() {}
/// compares::<vitrina::Presence<u8>, vitrina::Presence<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn compares<A: PartialEq<B>, B>() {}
/// compares::<vitrina::Presence<u8>, Option<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn compares<A: PartialEq<B>, B>() {}
/// compares::<Option<u8>, vitrina::Presence<u8>>();
/// ```
#[cfg(doctest)]
mod must_not_compile {}
