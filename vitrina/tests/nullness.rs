//! `Nullness` as a generated tree in a downstream crate meets it: the built-in derives on a struct
//! that wraps another bounded item, a projection of a projection, the orphan rule for the tree's
//! own impls beside vitrina's `Option` impl, and a projection as the only use of a parameter.

use core::marker::PhantomData;
use std::{collections::HashMap, time::Duration};

use vitrina::Nullness;

/// This tree's scope.
pub enum Scope {}

/// A second tree in the same crate, with impls for the types the first one implements too.
mod other {
  pub enum Scope {}

  impl vitrina::Nullness<Scope> for std::time::Duration {
    type NonNull = Self;
  }

  impl<A0, A1> vitrina::Nullness<Scope> for std::collections::HashMap<A0, A1> {
    type NonNull = Self;
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
  id: u32,
}

impl Nullness<Scope> for User {
  type NonNull = Self;
}

// A foreign type and a generic foreign type: `Scope` is local, so the orphan rule admits both.
impl Nullness<Scope> for Duration {
  type NonNull = Self;
}

impl<A0, A1> Nullness<Scope> for HashMap<A0, A1> {
  type NonNull = Self;
}

#[derive(Debug, Clone)]
pub struct Page<T: Nullness<Scope>> {
  first: T::NonNull,
  maybe: T,
  #[allow(
    clippy::type_complexity,
    reason = "the marker's original form is part of the derive test"
  )]
  __phantom: PhantomData<fn() -> (T, T::NonNull)>,
}

impl<T: Nullness<Scope>> Page<T> {
  fn new(first: T::NonNull, maybe: T) -> Self {
    Self {
      first,
      maybe,
      __phantom: PhantomData,
    }
  }
}

/// A struct that wraps `Page<U>`: its marker names `U::NonNull`, which its derives need for the
/// inner page's.
#[derive(Debug, Clone)]
pub struct Shelf<U: Nullness<Scope>> {
  page: Page<U>,
  #[allow(
    clippy::type_complexity,
    reason = "the marker's original form is part of the derive test"
  )]
  __phantom: PhantomData<fn() -> (U, U::NonNull)>,
}

/// A struct that wraps `Page<U!>`, which is `Page<U::NonNull>`.
#[derive(Debug, Clone)]
pub struct NonNullShelf<U: Nullness<Scope>> {
  page: Page<U::NonNull>,
  #[allow(
    clippy::type_complexity,
    reason = "the marker's original form is part of the derive test"
  )]
  __phantom: PhantomData<fn() -> (U, U::NonNull)>,
}

/// An enum whose only use of `T` is its projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice<T: Nullness<Scope>> {
  X(T::NonNull),
}

/// The non-null form of the non-null form is the non-null form, under the one bound.
fn idempotent<S, U: Nullness<S>>(
  value: <<U as Nullness<S>>::NonNull as Nullness<S>>::NonNull,
) -> <U as Nullness<S>>::NonNull {
  value
}

fn has<S, X: Nullness<S>>() {}

#[test]
fn a_shelf_of_a_nullable_page_derives_debug_and_clone() {
  let shelf: Shelf<Option<User>> = Shelf {
    page: Page::new(User { id: 1 }, None),
    __phantom: PhantomData,
  };
  let copy = shelf.clone();
  let first: &User = &copy.page.first;
  let maybe: &Option<User> = &copy.page.maybe;
  assert_eq!(first, &User { id: 1 });
  assert_eq!(maybe, &None);
  let text = format!("{shelf:?}");
  assert!(text.contains("first: User { id: 1 }"), "{text}");
  assert!(text.contains("maybe: None"), "{text}");
}

#[test]
fn a_shelf_of_a_non_null_page_derives_debug_and_clone() {
  let shelf: NonNullShelf<Option<User>> = NonNullShelf {
    page: Page::new(User { id: 2 }, User { id: 3 }),
    __phantom: PhantomData,
  };
  let copy = shelf.clone();
  let first: &User = &copy.page.first;
  let maybe: &User = &copy.page.maybe;
  assert_eq!((first.id, maybe.id), (2, 3));
  let text = format!("{shelf:?}");
  assert!(text.contains("maybe: User { id: 3 }"), "{text}");
}

#[test]
fn a_projection_of_a_projection_is_the_projection() {
  let user: User = idempotent::<Scope, Option<User>>(User { id: 4 });
  assert_eq!(user.id, 4);
  let user: User = idempotent::<Scope, User>(User { id: 5 });
  assert_eq!(user.id, 5);
}

#[test]
fn the_trees_impls_and_vitrinas_cohere() {
  has::<Scope, Duration>();
  has::<Scope, HashMap<String, u8>>();
  has::<other::Scope, Duration>();
  has::<other::Scope, HashMap<String, u8>>();
  has::<Scope, Option<Duration>>();
  has::<other::Scope, Option<HashMap<String, u8>>>();

  let page: Page<Option<Duration>> = Page::new(Duration::from_secs(1), None);
  let first: Duration = page.first;
  let maybe: Option<Duration> = page.maybe;
  assert_eq!((first, maybe), (Duration::from_secs(1), None));

  let page: Page<HashMap<String, u8>> = Page::new(HashMap::new(), HashMap::new());
  assert!(page.first.is_empty() && page.maybe.is_empty());
}

#[test]
fn a_projection_is_a_use_of_its_parameter() {
  let choice: Choice<Option<User>> = Choice::X(User { id: 6 });
  let copy = choice.clone();
  assert_eq!(copy, Choice::X(User { id: 6 }));
  let Choice::X(user) = choice;
  assert_eq!(user.id, 6);
}
