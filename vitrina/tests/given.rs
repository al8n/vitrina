//! `Given` as a downstream crate uses it: what reads alike, what gives a member, `const` use, the
//! views, and a default that is an object.

use std::{
  collections::{HashMap, HashSet},
  convert::Infallible,
};

use vitrina::{Given, Viewable};

const fn changed(mut member: Given<u8>, value: u8) -> Given<u8> {
  *member.get_mut() = value;
  member
}

const LEFT_OUT: Given<u8> = Given::left_out(20);
const SAME: Given<u8> = Given::new(20);
const CHANGED: Given<u8> = changed(LEFT_OUT, 5);

const _: () = assert!(LEFT_OUT.is_left_out() && !LEFT_OUT.is_given() && LEFT_OUT.copied() == 20);
const _: () = assert!(SAME.is_given() && !SAME.is_left_out() && *SAME.get() == 20);
const _: () = assert!(CHANGED.is_given() && CHANGED.copied() == 5);
const _: () = assert!(LEFT_OUT.given().is_none() && matches!(SAME.given(), Some(&20)));

#[test]
fn left_out_and_given_read_alike() {
  assert_eq!(LEFT_OUT.get(), SAME.get());
  assert_eq!(LEFT_OUT.into_inner(), 20);
  assert_eq!(Viewable::view(&LEFT_OUT), Viewable::view(&SAME));
}

#[test]
fn the_defaults_own_value_can_be_given() {
  assert_eq!(LEFT_OUT.given(), None);
  assert_eq!(Given::new(20).given(), Some(&20));
  assert!(Given::from(20).is_given());
}

#[test]
fn a_borrow_for_a_change_gives_it() {
  let mut member = Given::left_out(String::from("a"));
  member.get_mut().push('b');
  assert_eq!(member.given().map(String::as_str), Some("ab"));

  // Whether or not anything is written.
  let mut member = Given::left_out(1_u8);
  let _ = member.get_mut();
  assert!(member.is_given());
}

// The views of a `String`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[test]
fn a_mutable_view_gives_it() {
  let mut member = Given::left_out(String::from("ada"));
  let view: &mut str = vitrina::ViewableMut::view_mut(&mut member);
  view.make_ascii_uppercase();
  assert_eq!(member.given().map(String::as_str), Some("ADA"));

  let mut member = Given::left_out(1_u8);
  *vitrina::ViewableMut::view_ref_mut(&mut member) = 2;
  assert_eq!(member.given(), Some(&2));
}

// The views of a `String`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[test]
fn a_read_does_not_give_it() {
  let member = Given::left_out(String::from("ada"));
  let view: &str = Viewable::view(&member);
  let storage: &String = Viewable::view_ref(&member);
  assert_eq!(
    (view, storage.as_str(), member.get().as_str()),
    ("ada", "ada", "ada")
  );
  assert!(member.is_left_out());
  assert!(member.map(|text| text.len()).is_left_out());
}

#[test]
fn map_keeps_the_mark() {
  assert_eq!(Given::left_out(2_u8).map(u32::from).given(), None);
  assert_eq!(Given::new(2_u8).map(u32::from).given(), Some(&2_u32));
}

#[test]
fn equality_and_the_hash_pass_over_the_mark() {
  assert_eq!(Given::new(20), Given::left_out(20));
  assert_ne!(Given::new(20), Given::new(21));
  assert_ne!(Given::left_out(20), Given::left_out(21));
  assert_eq!(
    HashSet::from([Given::new(20), Given::left_out(20)]).len(),
    1
  );

  let mut cache = HashMap::new();
  cache.insert(Given::left_out(20), "the page");
  assert_eq!(cache.get(&Given::new(20)), Some(&"the page"));
}

#[test]
fn debug_shows_the_mark() {
  assert_eq!(format!("{:?}", Given::new(20)), "Given(20)");
  assert_eq!(format!("{:?}", Given::left_out(20)), "LeftOut(20)");
}

#[test]
fn a_null_that_was_given_is_told_from_a_default() {
  let default: Given<Option<u8>> = Given::left_out(Some(1));
  let null: Given<Option<u8>> = Given::new(None);
  assert_eq!((default.given(), null.given()), (None, Some(&None)));
  let view: Option<u8> = Viewable::view(&null);
  assert_eq!(view, None);
}

#[test]
fn it_asks_nothing_of_its_type() {
  let none: Given<Option<Infallible>> = Given::left_out(None);
  assert!(none.get().is_none() && none.is_left_out());
}

#[cfg(all(feature = "derive", any(feature = "std", feature = "alloc")))]
#[test]
fn a_derived_getter_answers_the_value() {
  #[derive(vitrina::View)]
  struct ProductsArgs {
    #[view(mut, with(type = String, fn = Given::new))]
    after: Given<String>,
    #[view(get(type = u32, fn = Given::copied, const), with(type = u32, fn = Given::new))]
    first: Given<u32>,
  }

  let args = ProductsArgs {
    after: Given::left_out(String::from("a")),
    first: Given::left_out(20),
  };
  assert_eq!((args.after(), args.first()), ("a", 20));

  let mut args = args.with_first(20);
  assert!(args.first.is_given() && args.after.is_left_out());
  args.after_mut().make_ascii_uppercase();
  assert_eq!(args.after.given().map(String::as_str), Some("A"));
}
