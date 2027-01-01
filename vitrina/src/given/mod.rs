//! `Given`, a member of an input that has a default, and its views.

#[cfg(feature = "serde_1")]
mod serde;

use core::{
  fmt,
  hash::{Hash, Hasher},
};

use crate::{Ref, RefMut, View, ViewMut, Viewable, ViewableMut};

/// A member of an input that has a default: its value, and whether somebody gave it.
///
/// Left out, it reads as its default. Given, it reads as what was given, which can be the
/// default's own value. The two read alike, so a reader need not know of the mark. **Who sends an
/// input sends what was given, and nothing else:** the default belongs to the receiver, which can
/// have another one by now.
///
/// ```
/// use vitrina::Given;
///
/// struct ProductsArgs {
///   first: Given<u32>,
/// }
///
/// let mut args = ProductsArgs { first: Given::left_out(20) };
/// assert_eq!((*args.first.get(), args.first.is_given()), (20, false));
///
/// args.first = Given::new(20);
/// assert_eq!((*args.first.get(), args.first.is_given()), (20, true));
/// ```
///
/// # Which type a member has
///
/// | The member | Its type |
/// |---|---|
/// | can be null, and has no default | [`Presence<T>`](crate::Presence) |
/// | has a default | `Given<T>` |
/// | has a default, and can be null | `Given<Option<T>>`: `None` is a null that was given, or the default |
/// | can be left out, is never null, and has no default that the program knows | `Option<T>`: `None` is left out |
///
/// # A default that is an object
///
/// The value of a `Given` can have marks inside: an input object that has members with defaults.
/// Build the default as it is written: what is written in it is given, and what is left out of it
/// is left out. After [`get_mut`](Self::get_mut) the whole is given, and the marks inside say what
/// of it is sent. Were a written member marked as left out, the sender would read one value, and
/// the receiver would take its own.
///
/// ```
/// use vitrina::Given;
///
/// #[derive(Clone)]
/// struct Filter {
///   currency: Given<&'static str>,
///   limit: Given<u32>,
/// }
///
/// // `filter: Filter! = { currency: "NZD" }`, where a `Filter` by itself has "EUR" and 10.
/// let mut filter = Given::left_out(Filter {
///   currency: Given::new("NZD"),
///   limit: Given::left_out(10),
/// });
/// assert!(!filter.is_given());
///
/// filter.get_mut().limit = Given::new(5);
/// assert!(filter.is_given());
/// assert!(filter.get().currency.is_given());
/// ```
///
/// # What is equal
///
/// `==` and the hash look at the value and pass over the mark, since two members that read alike
/// are one key of a cache. `Debug` shows the mark.
///
/// ```
/// use vitrina::Given;
///
/// assert_eq!(Given::new(20), Given::left_out(20));
/// assert_eq!(format!("{:?} {:?}", Given::new(20), Given::left_out(20)), "Given(20) LeftOut(20)");
/// ```
///
/// # What it leaves out
///
/// - `Default`: the default is the schema's, and not the type's.
/// - `Deref` and `DerefMut`: a write through the second would give the member without a word.
/// - An order: `PartialOrd` and `Ord`.
/// - It is no [`Layer`](crate::Layer): it is an input, and not what a column holds.
///
/// # Views
///
/// `Given<T>` has the runtime views of `T`: a getter of a `Given<String>` answers a `&str`. **A
/// mutable view gives the member,** whether or not anything is written through it. It has no
/// `const` view: a `const` getter goes through [`get`](Self::get) or [`copied`](Self::copied).
///
/// # serde
///
/// Under serde (feature `serde_1`), every field of this type takes this attribute, with a function
/// that answers the member left out:
///
/// ```text
/// #[serde(default = "left_out_first", skip_serializing_if = "::vitrina::Given::is_left_out")]
/// ```
///
#[cfg_attr(feature = "serde_1", doc = "```")]
#[cfg_attr(not(feature = "serde_1"), doc = "```ignore")]
/// use serde::{Deserialize, Serialize};
/// use vitrina::Given;
///
/// fn left_out_first() -> Given<u32> {
///   Given::left_out(20)
/// }
///
/// #[derive(Serialize, Deserialize)]
/// struct ProductsArgs {
///   #[serde(default = "left_out_first", skip_serializing_if = "::vitrina::Given::is_left_out")]
///   first: Given<u32>,
/// }
///
/// let args: ProductsArgs = serde_json::from_str("{}").unwrap();
/// assert_eq!((*args.first.get(), args.first.is_given()), (20, false));
/// assert_eq!(serde_json::to_string(&args).unwrap(), "{}");
///
/// let args: ProductsArgs = serde_json::from_str(r#"{"first":20}"#).unwrap();
/// assert!(args.first.is_given());
/// assert_eq!(serde_json::to_string(&args).unwrap(), r#"{"first":20}"#);
/// ```
///
/// - **The shape** is a newtype struct named `Given` around the value. Most formats write a
///   newtype struct as its content.
/// - **A forgotten attribute is an error.** Without `default`, a missing field is serde's error
///   "missing field", for a `Given<Option<T>>` too. Without `skip_serializing_if`, writing a
///   member that was left out is an error that names the attribute.
/// - **A format that is not self-describing** has no place for a member that was left out, and
///   `skip_serializing_if` must not be used with it.
#[derive(Clone, Copy)]
pub struct Given<T> {
  /// What it reads as.
  value: T,
  /// Whether somebody gave it.
  given: bool,
}

impl<T> Given<T> {
  /// A member that nobody gave, which reads as `default`.
  pub const fn left_out(default: T) -> Self {
    Self {
      value: default,
      given: false,
    }
  }

  /// A member that was given as `value`, the default's own value among them.
  pub const fn new(value: T) -> Self {
    Self { value, given: true }
  }

  /// Returns `true` when somebody gave it.
  pub const fn is_given(&self) -> bool {
    self.given
  }

  /// Returns `true` when nobody gave it, and it reads as its default.
  pub const fn is_left_out(&self) -> bool {
    !self.given
  }

  /// Borrows the value, given or not.
  pub const fn get(&self) -> &T {
    &self.value
  }

  /// Copies the value, given or not.
  pub const fn copied(&self) -> T
  where
    T: Copy,
  {
    self.value
  }

  /// Borrows what was given: what is sent. `None` when nobody gave it.
  pub const fn given(&self) -> Option<&T> {
    if self.given { Some(&self.value) } else { None }
  }

  /// Borrows the value for a change, and gives the member, whether or not anything is written.
  pub const fn get_mut(&mut self) -> &mut T {
    self.given = true;
    &mut self.value
  }

  /// Returns the value, given or not.
  pub fn into_inner(self) -> T {
    self.value
  }

  /// Applies `f` to the value. What was left out stays so.
  pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Given<U> {
    Given {
      value: f(self.value),
      given: self.given,
    }
  }
}

impl<T> From<T> for Given<T> {
  fn from(value: T) -> Self {
    Self::new(value)
  }
}

impl<T: PartialEq> PartialEq for Given<T> {
  fn eq(&self, other: &Self) -> bool {
    self.value == other.value
  }
}

impl<T: Eq> Eq for Given<T> {}

impl<T: Hash> Hash for Given<T> {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.value.hash(state);
  }
}

impl<T: fmt::Debug> fmt::Debug for Given<T> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_tuple(if self.given { "Given" } else { "LeftOut" })
      .field(&self.value)
      .finish()
  }
}

impl<T: Viewable> Viewable for Given<T> {
  type View<'a>
    = View<'a, T>
  where
    Self: 'a;
  type Ref<'a>
    = Ref<'a, T>
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    self.value.view()
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self.value.view_ref()
  }
}

impl<T: ViewableMut> ViewableMut for Given<T> {
  type ViewMut<'a>
    = ViewMut<'a, T>
  where
    Self: 'a;
  type RefMut<'a>
    = RefMut<'a, T>
  where
    Self: 'a;

  fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
    self.get_mut().view_mut()
  }

  fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
    self.get_mut().view_ref_mut()
  }
}

/// What `Given` must not have. Each case differs from the twin above it in one type, and only the
/// twin compiles.
///
/// `Default`:
///
/// ```
/// fn defaults<T: Default>() {}
/// defaults::<vitrina::Presence<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn defaults<T: Default>() {}
/// defaults::<vitrina::Given<u8>>();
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
/// derefs::<vitrina::Given<u8>>();
/// ```
///
/// An order:
///
/// ```
/// fn orders<T: PartialOrd>() {}
/// orders::<Option<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn orders<T: PartialOrd>() {}
/// orders::<vitrina::Given<u8>>();
/// ```
///
/// A layer:
///
/// ```
/// fn is_layer<L: vitrina::Layer>() {}
/// is_layer::<Option<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn is_layer<L: vitrina::Layer>() {}
/// is_layer::<vitrina::Given<u8>>();
/// ```
#[cfg(doctest)]
mod must_not_compile {}
