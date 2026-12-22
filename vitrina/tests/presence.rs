//! `Presence` as a downstream crate uses it: each method in each state, the derives, `const` use,
//! the conversion from a value, and the views.

use std::{collections::HashSet, convert::Infallible};

use vitrina::{Presence, Viewable, ViewableMut};

const fn bumped(mut input: Presence<u8>) -> Presence<u8> {
  if let Presence::Value(value) = input.as_mut() {
    *value += 1;
  }
  input
}

const ABSENT: Presence<u8> = bumped(Presence::Absent);
const NULL: Presence<u8> = bumped(Presence::Null);
const VALUE: Presence<u8> = bumped(Presence::Value(1));

const _: () = assert!(ABSENT.is_absent() && NULL.is_null() && VALUE.is_value());
const _: () = assert!(matches!(VALUE.as_ref(), Presence::Value(&2)));

#[test]
fn each_state_answers_to_its_own_name_alone() {
  let states = [Presence::Absent, Presence::Null, Presence::Value(1_u8)];
  assert_eq!(states.map(|state| state.is_absent()), [true, false, false]);
  assert_eq!(states.map(|state| state.is_null()), [false, true, false]);
  assert_eq!(states.map(|state| state.is_value()), [false, false, true]);
}

#[test]
fn the_default_is_absent_whatever_the_type() {
  // `Infallible` has no `Default`.
  assert!(Presence::<Infallible>::default().is_absent());
}

#[test]
fn as_ref_borrows_the_value() {
  let input = Presence::Value(String::from("a"));
  assert_eq!(input.as_ref(), Presence::Value(&String::from("a")));
  assert_eq!(Presence::<String>::Absent.as_ref(), Presence::Absent);
  assert_eq!(Presence::<String>::Null.as_ref(), Presence::Null);
}

#[test]
fn as_mut_borrows_the_value_for_mutation() {
  let mut input = Presence::Value(String::from("a"));
  if let Presence::Value(text) = input.as_mut() {
    text.push('b');
  }
  assert_eq!(input, Presence::Value(String::from("ab")));
  assert_eq!(Presence::<u8>::Absent.as_mut(), Presence::Absent);
  assert_eq!(Presence::<u8>::Null.as_mut(), Presence::Null);
}

#[test]
fn as_deref_borrows_the_target() {
  let input = Presence::Value(String::from("a"));
  let text: Presence<&str> = input.as_deref();
  assert_eq!(text, Presence::Value("a"));
  assert_eq!(Presence::<String>::Absent.as_deref(), Presence::Absent);
  assert_eq!(Presence::<String>::Null.as_deref(), Presence::Null);
}

#[test]
fn map_keeps_absent_and_null_apart() {
  assert_eq!(Presence::Value(2_u8).map(u32::from), Presence::Value(2_u32));
  assert_eq!(Presence::<u8>::Absent.map(u32::from), Presence::Absent);
  assert_eq!(Presence::<u8>::Null.map(u32::from), Presence::Null);
}

#[test]
fn a_value_converts() {
  let input: Presence<u8> = 1_u8.into();
  assert_eq!(input, Presence::Value(1));
}

#[test]
fn an_option_converts_into_a_value_that_holds_it() {
  let some: Presence<Option<u8>> = Presence::from(Some(1));
  assert_eq!(some, Presence::Value(Some(1)));
  let none: Presence<Option<u8>> = Presence::from(None);
  assert_eq!(none, Presence::Value(None));
}

#[test]
fn the_derives_tell_the_states_apart() {
  let states = [Presence::Absent, Presence::Null, Presence::Value(1_u8)];
  let copies = states;
  assert_eq!(states, copies);
  assert_eq!(HashSet::from(states).len(), 3);
  assert_ne!(Presence::<u8>::Absent, Presence::Null);
  assert_ne!(Presence::Value(1), Presence::Value(2));
  assert_eq!(format!("{states:?}"), "[Absent, Null, Value(1)]");

  let owned = Presence::Value(String::from("a"));
  let clone = owned.clone();
  assert_eq!(owned, clone);
}

#[test]
fn the_views_stay_inside_the_case() {
  let mut input = Presence::Value(1_u8);
  let view: Presence<u8> = Viewable::view(&input);
  assert_eq!(view, Presence::Value(1));
  let storage: Presence<&u8> = Viewable::view_ref(&input);
  assert_eq!(storage, Presence::Value(&1));
  let view: Presence<&mut u8> = ViewableMut::view_mut(&mut input);
  assert_eq!(
    view.map(|value| std::mem::replace(value, 2)),
    Presence::Value(1)
  );
  let storage: Presence<&mut u8> = ViewableMut::view_ref_mut(&mut input);
  assert_eq!(storage, Presence::Value(&mut 2));

  for mut empty in [Presence::<u8>::Absent, Presence::Null] {
    assert_eq!(Viewable::view(&empty), empty);
    assert_eq!(Viewable::view_ref(&empty).is_null(), empty.is_null());
    assert_eq!(Viewable::view_ref(&empty).is_absent(), empty.is_absent());
    let (absent, null) = (empty.is_absent(), empty.is_null());
    let view = ViewableMut::view_mut(&mut empty);
    assert_eq!((view.is_absent(), view.is_null()), (absent, null));
    let storage = ViewableMut::view_ref_mut(&mut empty);
    assert_eq!((storage.is_absent(), storage.is_null()), (absent, null));
  }
}

#[cfg(all(feature = "derive", any(feature = "std", feature = "alloc")))]
#[test]
fn a_derived_getter_answers_the_view() {
  #[derive(vitrina::View)]
  struct Patch {
    #[view(mut)]
    bio: Presence<String>,
  }

  let mut patch = Patch {
    bio: Presence::Value(String::from("ada")),
  };
  let bio: Presence<&str> = patch.bio();
  assert_eq!(bio, Presence::Value("ada"));
  if let Presence::Value(text) = patch.bio_mut() {
    text.make_ascii_uppercase();
  }
  assert_eq!(patch.bio(), Presence::Value("ADA"));

  patch.bio = Presence::Null;
  assert_eq!(patch.bio(), Presence::Null);
}
