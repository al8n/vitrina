use core::{cell::Cell, marker::PhantomData};
use std::{cell::RefCell, rc::Rc};
use vitrina::View;

mod attributed_values {
  #![deny(warnings)]

  use core::cell::RefCell;
  use vitrina::View;

  #[deprecated]
  const fn legacy() -> u8 {
    7
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct Defaults {
    #[view(default(value = #[allow(deprecated)] { legacy() }, fn(attrs(cfg(any())))))]
    fallback: u8,
    #[view(default(value = #[allow(deprecated)] { legacy() }, fn(attrs(cfg(test)))))]
    selected: u8,
    #[view(default(value = #[allow(deprecated)] { &[legacy()] }, const))]
    promoted: &'static [u8],
    #[view(default(value = 11))]
    sibling: u8,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(cell: &RefCell<u8>, early: bool)))]
  struct Scope {
    #[view(new(init(value = #[allow(unused)] *cell.borrow())))]
    first: u8,
    #[view(new(init(value = cell.try_borrow_mut().is_ok())))]
    second: bool,
    #[view(new(init(value = #[allow(unused)] {
      if early {
        return Self { first: 20, second: true, branch: 21 };
      }
      17
    })))]
    branch: u8,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new)]
  struct Configured {
    #[cfg(test)]
    #[deprecated]
    #[view(new(init(value = #[allow(deprecated)] { legacy() })))]
    value: u8,
  }

  #[test]
  fn attributed_values_keep_lints_promotion_and_constructor_scope() {
    #[allow(deprecated)]
    let expected = legacy();
    assert_eq!(expected, 7);
    assert_eq!(Defaults::default_selected(), 7);
    assert_eq!(Defaults::DEFAULT_PROMOTED, &[7]);
    for value in [Defaults::new(), Defaults::default()] {
      assert_eq!((value.fallback, value.selected, value.sibling), (7, 7, 11));
      assert_eq!(value.promoted, &[7]);
    }

    let cell = RefCell::new(9);
    let value = Scope::new(&cell, false);
    assert_eq!((value.first, value.second, value.branch), (9, false, 17));
    let early = Scope::new(&cell, true);
    assert_eq!((early.first, early.second, early.branch), (20, true, 21));

    let value = Configured::new();
    #[allow(deprecated)]
    let field = value.value;
    assert_eq!(field, 7);
  }
}

thread_local! {
  static EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

fn record(event: &'static str) {
  EVENTS.with(|events| events.borrow_mut().push(event));
}

fn convert<'a, T: 'a>(value: T) -> (T, &'a ()) {
  record("convert");
  (value, &())
}

fn from_path<'a, T: 'a>() -> (Option<T>, &'a ()) {
  record("path");
  (None, &())
}

fn from_default<'a, T: 'a>() -> (Option<T>, &'a ()) {
  record("default");
  (None, &())
}

#[derive(View)]
#[view(skip(get), new(args(_owner: &'a T)))]
struct Converted<'a, T> {
  #[view(new(type = T, fn = convert))]
  pair: (T, &'a ()),
  #[view(new(init = from_path))]
  from_path: (Option<T>, &'a ()),
  #[view(default(value = from_default()))]
  from_default: (Option<T>, &'a ()),
}

#[test]
fn sibling_argument_supplies_well_formedness_to_all_isolated_helpers() {
  EVENTS.with(|events| events.borrow_mut().clear());
  let text = String::from("borrowed");
  let owner = text.as_str();
  let result = Converted::new(owner, &owner);
  assert_eq!(result.pair.0, "borrowed");
  assert!(result.from_path.0.is_none());
  assert!(result.from_default.0.is_none());
  EVENTS.with(|events| assert_eq!(&*events.borrow(), &["convert", "path", "default"]));
}

struct FallibleValue<T> {
  value: T,
  fail: bool,
}

fn try_convert<'a, T: 'a>(input: FallibleValue<T>) -> Result<(T, &'a ()), &'a str> {
  record("try_convert");
  if input.fail {
    Err("bad input")
  } else {
    Ok((input.value, &()))
  }
}

#[derive(View)]
#[view(skip(get), try_new(error = &'a str, args(_owner: &'a T)))]
struct Fallible<'a, T> {
  #[view(new(ctor = try_new, type = FallibleValue<T>, fn = try_convert, try))]
  pair: (T, &'a ()),
  #[view(default(value = from_default()))]
  fallback: (Option<T>, &'a ()),
}

#[test]
fn fallible_helpers_preserve_evaluation_order_and_short_circuiting() {
  let owner = String::from("owner");
  EVENTS.with(|events| events.borrow_mut().clear());
  let result = Fallible::try_new(
    FallibleValue {
      value: String::from("value"),
      fail: false,
    },
    &owner,
  )
  .unwrap();
  assert_eq!(result.pair.0, "value");
  assert!(result.fallback.0.is_none());
  EVENTS.with(|events| assert_eq!(&*events.borrow(), &["try_convert", "default"]));

  EVENTS.with(|events| events.borrow_mut().clear());
  assert!(matches!(
    Fallible::try_new(
      FallibleValue {
        value: String::from("value"),
        fail: true,
      },
      &owner,
    ),
    Err("bad input")
  ));
  EVENTS.with(|events| assert_eq!(&*events.borrow(), &["try_convert"]));
}

fn field_owner<T>(_: &T) -> usize {
  3
}

#[derive(View)]
#[view(skip(get), new)]
struct FieldWitness<'a, T> {
  #[view(new(type = T, fn = convert))]
  pair: (T, &'a ()),
  #[cfg(test)]
  #[view(new(type = &'a T, fn = field_owner))]
  owner: usize,
  #[cfg(not(test))]
  disabled: MissingType<'a, T>,
}

#[test]
fn sibling_conversion_input_is_a_witness_under_cfg() {
  let owner = String::from("owner");
  let result = FieldWitness::new(String::from("value"), &owner);
  assert_eq!((result.pair.0.as_str(), result.owner), ("value", 3));
}

struct DropToken(Rc<Cell<usize>>);

impl Drop for DropToken {
  fn drop(&mut self) {
    self.0.set(self.0.get() + 1);
  }
}

macro_rules! owner_type {
  ($lifetime:lifetime, $ty:ty) => {
    (&$lifetime $ty, DropToken)
  };
}

#[derive(View)]
#[view(skip(get), new(args(owner: owner_type!('a, T))))]
struct MacroInput<'a, T> {
  #[view(new(type = T, fn = convert))]
  pair: (T, &'a ()),
  #[view(new(init(value = owner.1)))]
  token: DropToken,
}

#[test]
fn opaque_type_witness_borrows_before_the_builder_moves_its_argument() {
  let owner = String::from("owner");
  let drops = Rc::new(Cell::new(0));
  let result = MacroInput::new(String::from("value"), (&owner, DropToken(drops.clone())));
  assert_eq!(result.pair.0, "value");
  assert_eq!(result.token.0.get(), 0);
  assert_eq!(drops.get(), 0);
  drop(result);
  assert_eq!(drops.get(), 1);
}

#[derive(View)]
#[view(skip(get), new(args(owner: (&'a T, impl Into<u32>))))]
struct ImplTraitInput<'a, T> {
  #[view(new(type = T, fn = convert))]
  pair: (T, &'a ()),
  #[view(new(init(value = owner.1.into())))]
  count: u32,
}

#[test]
fn nested_impl_trait_witness_keeps_the_original_argument_type_inferred() {
  let owner = String::from("owner");
  let result = ImplTraitInput::new(String::from("value"), (&owner, 7_u8));
  assert_eq!((result.pair.0.as_str(), result.count), ("value", 7));
}

mod mixed_tuple_witness {
  #![deny(warnings)]
  #![allow(unknown_lints, renamed_and_removed_lints)]

  use super::{Cell, DropToken, Rc, View};

  fn make<'a, T: 'a>() -> (Option<T>, &'a ()) {
    (None, &())
  }

  fn chain<'short, 'long: 'short>() -> core::marker::PhantomData<(&'short (), &'long ())> {
    core::marker::PhantomData
  }

  macro_rules! copied {
    () => { impl Copy };
  }

  macro_rules! failure {
    ($ty:ty) => {
      &$ty
    };
  }

  trait Family {
    type Arg<X>;
  }

  impl Family for &str {
    type Arg<X> = X;
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: (&'a T, Option<impl Copy>))))]
  struct Plain<'a, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: (&'a T, Option<copied!()>))))]
  struct Macro<'a, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: ((u8, (&'a T, Option<impl Copy>)), DropToken))))]
  struct Nested<'a, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: (&'a T, T::Arg<copied!()>))))]
  struct Projected<'a, T: Family> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: &'a (&'a T, Option<impl Copy>))))]
  struct BorrowedTuple<'a, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: &'a (T, Option<impl Copy>))))]
  struct BorrowedValue<'a, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: &(&'a T, Option<copied!()>))))]
  struct ElidedOuter<'a, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: &'a [(&'a T, Option<impl Copy>)])))]
  struct BorrowedSlice<'a, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: &'short mut (&'long T, Option<copied!()>))))]
  struct DistinctBorrows<'short, 'long, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'long ()),
    #[view(default(value = core::marker::PhantomData))]
    marker: core::marker::PhantomData<&'short ()>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: (&'a (T, Option<impl Copy>), U))))]
  struct UnrelatedSibling<'a, T, U> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
    #[view(default(value = core::marker::PhantomData))]
    marker: core::marker::PhantomData<U>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_source: &'short &'long Option<impl Copy>)))]
  struct NestedBorrow<'short, 'long> {
    #[view(default(value = chain::<'short, 'long>()))]
    marker: core::marker::PhantomData<(&'short (), &'long ())>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, try_new(
    error = failure!(T),
    attrs(allow(elided_named_lifetimes, mismatched_lifetime_syntaxes)),
    args(_source: ((&'a T, &'a impl Copy), (&'a impl Copy, Option<impl Copy>)))
  ))]
  struct Fallible<'a, T> {
    witness_1_1: ::core::primitive::u8,
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[test]
  fn visible_tuple_borrows_supply_default_helpers_without_moving_twice() {
    assert!(make::<u8>().0.is_none());
    let text = String::from("local");
    let borrowed = text.as_str();
    assert!(Plain::new((&borrowed, Some(1_u8))).pair.0.is_none());
    assert!(Macro::new((&borrowed, Some(2_u16))).pair.0.is_none());
    assert!(Projected::new((&borrowed, 3_u32)).pair.0.is_none());
    let first = 3_u8;
    let second = 4_u16;
    let fallible = Fallible::try_new(7, ((&borrowed, &first), (&second, Some(5_u8)))).unwrap();
    assert_eq!(fallible.witness_1_1, 7);
    assert!(fallible.pair.0.is_none());

    let drops = Rc::new(Cell::new(0));
    let nested = Nested::new(((4, (&borrowed, Some(5_u8))), DropToken(drops.clone())));
    assert!(nested.pair.0.is_none());
    assert_eq!(drops.get(), 1);
  }

  #[test]
  fn borrows_around_opaque_tuples_keep_their_visible_lifetimes() {
    let text = String::from("local");
    let borrowed = text.as_str();
    let inner = (&borrowed, Some(7_u8));
    assert!(BorrowedTuple::new(&inner).pair.0.is_none());
    assert!(ElidedOuter::new(&inner).pair.0.is_none());

    let owned = (borrowed, Some(9_u16));
    assert!(BorrowedValue::new(&owned).pair.0.is_none());
    let slice = [(&borrowed, Some(11_u8))];
    assert!(BorrowedSlice::new(&slice).pair.0.is_none());

    let mut mixed = (&borrowed, Some(13_u32));
    let value = DistinctBorrows::new(&mut mixed);
    assert!(value.pair.0.is_none());
    let _: core::marker::PhantomData<&()> = value.marker;
    mixed.1 = Some(15);
    assert_eq!(mixed.1, Some(15));

    static SOURCE: (u8, Option<u16>) = (1, Some(7));
    let separate = UnrelatedSibling::<'static, u8, &str>::new((&SOURCE, text.as_str()));
    assert!(separate.pair.0.is_none());
    let _: core::marker::PhantomData<&str> = separate.marker;
    let option = Some(17_u8);
    let long = &option;
    let nested_borrow = NestedBorrow::new(&long);
    assert_eq!(nested_borrow.marker, chain());
  }
}

const fn const_convert<'a, T: 'a>(value: T) -> (T, &'a ()) {
  (value, &())
}

#[derive(View)]
#[view(skip(get), new(const, args(_owner: (&'a T, impl Copy))))]
struct ConstWitness<'a, T> {
  #[view(new(type = T, fn = const_convert))]
  pair: (T, &'a ()),
}

const CONST_WITNESS: ConstWitness<'static, u8> = ConstWitness::new(19, (&42, 9_u8));

#[test]
fn opaque_witness_is_usable_in_const_constructors() {
  assert_eq!(CONST_WITNESS.pair.0, 19);
}

fn from_text<'a, T: 'a>(value: &str) -> Result<(Option<T>, &'a ()), &str> {
  if value == "ok" {
    Ok((None, &()))
  } else {
    Err(value)
  }
}

#[derive(View)]
#[view(skip(get), try_new(error = &str, args(_context: fn(&'a T))))]
struct ElidedError<'a, T> {
  #[view(new(ctor = try_new, type = &str, fn = from_text, try))]
  pair: (Option<T>, &'a ()),
}

#[test]
fn sibling_function_pointer_does_not_change_error_lifetime_elision() {
  fn context(_: &u32) {}
  let text = String::from("bad");
  let result = ElidedError::<u32>::try_new(text.as_str(), context);
  assert!(matches!(result, Err("bad")));
  let ok = ElidedError::<u32>::try_new("ok", context).unwrap();
  assert!(ok.pair.0.is_none());
}

mod opaque_error {
  #![allow(unknown_lints, renamed_and_removed_lints)]
  #![allow(elided_named_lifetimes, mismatched_lifetime_syntaxes)]

  use super::*;

  #[derive(View)]
  #[view(skip(get), try_new(error = &str, args(_owner: owner_type!('a, T))))]
  struct FallibleMacro<'a, T> {
    #[view(new(ctor = try_new, type = FallibleValue<T>, fn = try_convert, try))]
    pair: (T, &'a ()),
    #[view(default(value = PhantomData))]
    marker: PhantomData<T>,
  }

  fn make<'a, T: 'a>() -> (Option<T>, &'a ()) {
    (None, &())
  }

  struct Tag<T, X>(T, X);

  macro_rules! failure {
    ($ty:ty) => {
      &$ty
    };
  }

  #[derive(View)]
  #[view(
    skip(get), view = none,
    try_new(error = failure!(T), args(_source: &'a Option<impl Copy>))
  )]
  struct VisibleOpaqueBorrow<'a, T> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[test]
  fn visible_outer_borrow_anchors_an_opaque_error() {
    let text = String::from("local");
    let source = Some(text.as_str());
    let value = VisibleOpaqueBorrow::<&str>::try_new(&source).unwrap();
    assert!(value.pair.0.is_none());
  }

  #[derive(View)]
  #[view(skip(get), view = none, try_new(error = failure!(T), args(_tag: Tag<T, impl Copy>)))]
  struct OrdinaryErrorSource<'a, T> {
    ctx: &'a str,
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[test]
  fn ordinary_borrow_supplies_macro_error_lifetime() {
    let text = String::from("local");
    let tag = Tag(7_u8, 9_u16);
    assert_eq!((tag.0, tag.1), (7, 9));
    let value = OrdinaryErrorSource::try_new(text.as_str(), tag).unwrap();
    assert_eq!(value.ctx, "local");
    assert!(value.pair.0.is_none());
  }

  #[test]
  fn opaque_witness_preserves_the_elided_error_lifetime() {
    let owner = String::from("owner");
    let drops = Rc::new(Cell::new(0));
    let result = FallibleMacro::try_new(
      FallibleValue {
        value: String::from("value"),
        fail: false,
      },
      (&owner, DropToken(drops.clone())),
    )
    .unwrap();
    assert_eq!(result.pair.0, "value");
    assert_eq!(result.marker, PhantomData::<String>);
    assert_eq!(drops.get(), 1);
  }
}

#[derive(Clone, Debug)]
struct BorrowedError<'a>(&'a str);

impl core::fmt::Display for BorrowedError<'_> {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.write_str(self.0)
  }
}

impl std::error::Error for BorrowedError<'_> {}

mod borrowing_error {
  #![forbid(clippy::too_many_arguments)]

  use super::*;

  #[derive(View)]
  #[view(skip(get), try_new(error = Box<dyn std::error::Error + '_>))]
  struct BorrowingErrorConstructor<E: std::error::Error + Clone> {
    #[cfg(test)]
    #[view(new(ctor = try_new, type = &E, fn = Clone::clone))]
    fallback: E,
    #[cfg(not(test))]
    disabled: E,
    #[view(new(ctor = try_new, type = Result<u8, E>, fn = core::convert::identity, try))]
    value: u8,
  }

  #[test]
  fn fallible_conversion_error_keeps_the_sibling_input_lifetime() {
    let text = String::from("borrowed error");
    let error = BorrowedError(text.as_str());
    let success = BorrowingErrorConstructor::try_new(&error, Ok(7)).unwrap();
    assert_eq!(success.fallback.0, "borrowed error");
    assert_eq!(success.value, 7);
    let failure = BorrowingErrorConstructor::try_new(&error, Err(error.clone()));
    match failure {
      Ok(_) => panic!("expected a conversion error"),
      Err(error) => assert_eq!(error.to_string(), "borrowed error"),
    }
  }
}

trait Source<'a> {
  type Input: AsRef<str> + ?Sized;
}

struct Word<'a>(&'a str, PhantomData<Cell<&'a ()>>);

impl AsRef<str> for Word<'_> {
  fn as_ref(&self) -> &str {
    self.0
  }
}

fn word(value: &str) -> Word<'_> {
  Word(value, PhantomData)
}

struct Words;

impl<'a> Source<'a> for Words {
  type Input = Word<'a>;
}

trait SizedSource<'a> {
  type Input: AsRef<str>;
}

impl<'a> SizedSource<'a> for Words {
  type Input = Word<'a>;
}

fn count(value: impl AsRef<str>) -> usize {
  value.as_ref().len()
}

fn count_tuple((value,): (impl AsRef<str>,)) -> usize {
  count(value)
}

fn try_count(value: impl AsRef<str>) -> Result<usize, &'static str> {
  if value.as_ref().is_empty() {
    Err("empty")
  } else {
    Ok(count(value))
  }
}

#[derive(View)]
#[view(skip(get), new(bound = "for<'b> <S as Source<'b>>::Input: Sized"))]
struct Projection<S: for<'a> Source<'a>> {
  source: S,
  #[view(
    new(type = <S as Source<'_>>::Input, fn = count),
    set(type = <S as Source<'_>>::Input, fn = count, bound = "for<'b> <S as Source<'b>>::Input: Sized"),
    with(type = <S as Source<'_>>::Input, fn = count, bound = "for<'b> <S as Source<'b>>::Input: Sized")
  )]
  length: usize,
  #[cfg(test)]
  #[view(new(type = (<S as Source<'_>>::Input,), fn = count_tuple))]
  other: usize,
}

#[derive(View)]
#[view(
  skip(get),
  try_new(error = &'static str, bound = "for<'b> <S as Source<'b>>::Input: Sized")
)]
struct TryProjection<S: for<'a> Source<'a>> {
  source: S,
  #[view(new(ctor = try_new, type = <S as Source<'_>>::Input, fn = try_count, try))]
  length: usize,
}

#[derive(View)]
#[view(
  skip(get),
  new(
    args(first: <S as Source<'_>>::Input, second: <S as Source<'_>>::Input),
    bound = "for<'b> <S as Source<'b>>::Input: Sized"
  )
)]
struct ProjectionArgs<S: for<'a> Source<'a>> {
  source: S,
  #[view(new(init(value = count(first) + count(second))))]
  length: usize,
}

#[derive(View)]
#[view(skip(get), new)]
struct NaturallySizedProjection<S: for<'a> SizedSource<'a>> {
  source: S,
  #[view(
    new(type = <S as SizedSource<'_>>::Input, fn = count),
    set(type = <S as SizedSource<'_>>::Input, fn = count),
    with(type = <S as SizedSource<'_>>::Input, fn = count)
  )]
  length: usize,
}

#[test]
fn explicitly_bounded_projections_keep_independent_input_lifetimes() {
  fn exercise<'a>(outer: &'a str) {
    let long = Word(outer, PhantomData::<Cell<&'a ()>>);
    let short_text = String::from("cat");
    let short = word(short_text.as_str());
    let mut record = Projection::new(Words, long, (short,));
    assert_eq!((record.length, record.other), (5, 3));
    record.set_length(word("updated"));
    let record = record.with_length(word("ok"));
    assert_eq!(record.length, 2);
    let _ = record.source;

    let long = Word(outer, PhantomData::<Cell<&'a ()>>);
    let args = ProjectionArgs::new(Words, long, word(short_text.as_str()));
    assert_eq!(args.length, 8);
    let _ = args.source;
  }
  exercise("outer");
}

#[test]
fn fallible_projection_conversion_accepts_a_user_sized_bound() {
  let input = String::from("value");
  let result = TryProjection::try_new(Words, word(input.as_str())).unwrap();
  assert_eq!(result.length, 5);
  let _ = result.source;
  assert!(matches!(
    TryProjection::try_new(Words, word("")),
    Err("empty")
  ));
}

#[test]
fn projection_with_a_sized_trait_contract_needs_no_extra_bound() {
  let text = String::from("sized");
  let mut value = NaturallySizedProjection::new(Words, word(text.as_str()));
  assert_eq!(value.length, 5);
  value.set_length(word("next"));
  let value = value.with_length(word("ok"));
  assert_eq!(value.length, 2);
  let _ = value.source;
}

#[derive(View)]
#[view(skip(get), view = none, try_new(error = &'a T))]
struct ErrorImpliedBounds<'a, T> {
  #[view(new(ctor = try_new, type = T, fn = convert))]
  pair: (T, &'a ()),
  #[cfg(test)]
  #[view(new(ctor = try_new, init = from_path))]
  path: (Option<T>, &'a ()),
  #[cfg(not(test))]
  disabled: MissingType<'a, T>,
  #[view(default(value = from_default()))]
  default: (Option<T>, &'a ()),
}

#[test]
fn error_type_supplies_bounds_to_conversion_path_and_default_helpers() {
  EVENTS.with(|events| events.borrow_mut().clear());
  let text = String::from("local");
  let drops = Rc::new(Cell::new(0));
  let result = ErrorImpliedBounds::try_new(MoveOnly {
    text: text.as_str(),
    drops: drops.clone(),
  })
  .ok()
  .unwrap();
  assert_eq!(result.pair.0.text, "local");
  assert!(result.path.0.is_none());
  assert!(result.default.0.is_none());
  EVENTS.with(|events| assert_eq!(&*events.borrow(), &["convert", "path", "default"]));
  assert_eq!(drops.get(), 0);
  drop(result);
  assert_eq!(drops.get(), 1);
}

fn take_with_error_lifetime<'a, T: 'a>(value: (Cell<&'a ()>, T)) -> usize {
  drop(value);
  1
}

#[derive(View)]
#[view(skip(get), view = none, try_new(error = &T))]
struct ElidedErrorBounds<T> {
  #[view(new(ctor = try_new, type = (Cell<&()>, T), fn = take_with_error_lifetime))]
  value: usize,
  #[view(default(value = PhantomData))]
  marker: PhantomData<T>,
}

struct MoveOnly<'a> {
  text: &'a str,
  drops: Rc<Cell<usize>>,
}

impl Drop for MoveOnly<'_> {
  fn drop(&mut self) {
    assert_eq!(self.text, "local");
    self.drops.set(self.drops.get() + 1);
  }
}

#[test]
fn elided_error_lifetime_preserves_invariant_input_without_extra_moves() {
  let text = String::from("local");
  let owner = ();
  let drops = Rc::new(Cell::new(0));
  let input = (
    Cell::new(&owner),
    MoveOnly {
      text: &text,
      drops: drops.clone(),
    },
  );
  let result = ElidedErrorBounds::try_new(input).ok().unwrap();
  assert_eq!(result.value, 1);
  assert_eq!(result.marker, PhantomData::<MoveOnly<'_>>);
  assert_eq!(drops.get(), 1);
}

const fn const_error_path<'a, T: 'a>() -> (Option<T>, &'a ()) {
  (None, &())
}

#[derive(View)]
#[view(skip(get), view = none, try_new(const, error = &'a T))]
struct ConstErrorBounds<'a, T> {
  #[view(new(ctor = try_new, type = T, fn = const_convert))]
  pair: (T, &'a ()),
  #[view(new(ctor = try_new, init = const_error_path))]
  path: (Option<T>, &'a ()),
}

const ERROR_BOUNDS: ConstErrorBounds<'static, u8> = match ConstErrorBounds::try_new(9) {
  Ok(value) => value,
  Err(_) => panic!("infallible conversion"),
};

#[test]
fn error_implied_bounds_work_in_const_constructors() {
  assert_eq!(ERROR_BOUNDS.pair.0, 9);
  assert!(ERROR_BOUNDS.path.0.is_none());
}

#[derive(View)]
#[view(skip(get), new(attrs(cfg(not(test)))), default)]
struct DisabledAutoDefault {
  #[view(default(value = 80))]
  value: u8,
}

#[derive(View)]
#[view(skip(get), new(attrs(cfg(test))), default)]
struct EnabledAutoDefault {
  #[view(default(value = 80), new(init(value = 31)))]
  value: u8,
}

#[derive(View)]
#[view(skip(get), new(attrs(cfg(test))), new(attrs(cfg(not(test)))), default)]
struct ExclusiveAutoDefault {
  #[view(new(init(value = 29)))]
  value: u8,
}

#[derive(View)]
#[view(
  skip(get),
  new(attrs(cfg_attr(test, cfg_attr(target_pointer_width = "64", cfg(not(test)))))),
  default
)]
struct NestedAutoDefault {
  #[view(default(value = 80), new(init(value = 31)))]
  value: u8,
}

struct NoDefault;

#[derive(View)]
#[view(skip(get), default)]
struct GatedDefaultFields<T> {
  #[cfg(not(test))]
  missing: T,
  #[view(default(value = PhantomData))]
  marker: PhantomData<T>,
  #[view(default(value = 17))]
  value: u8,
}

#[test]
fn automatic_default_follows_active_constructors_and_field_fallbacks() {
  assert_eq!(DisabledAutoDefault::default().value, 80);
  assert_eq!(EnabledAutoDefault::default().value, 31);
  assert_eq!(ExclusiveAutoDefault::default().value, 29);
  let expected = if cfg!(target_pointer_width = "64") {
    80
  } else {
    31
  };
  assert_eq!(NestedAutoDefault::default().value, expected);
  let generic = GatedDefaultFields::<NoDefault>::default();
  assert_eq!(generic.value, 17);
  assert_eq!(generic.marker, PhantomData::<NoDefault>);
}

mod raw_viewable_roles {
  use vitrina::{
    ConstOptionViewable, ConstOptionViewableMut, ConstViewable, ConstViewableMut, Viewable,
    ViewableMut,
  };

  struct ConstRecord<'s> {
    label: &'s str,
    value: u8,
  }

  vitrina::viewable! {
    impl ['s] ConstRecord<'s> {
      r#view(value) -> &'s str { value.label }
      r#view_ref<'r#borrow>(r#type) -> &'r#borrow Self { r#type }
      r#view_mut<'m>(value) -> &'m mut u8 { &mut value.value }
      r#view_ref_mut<'m>(value) -> &'m mut Self { value }
    }
  }

  struct Runtime(u8);

  vitrina::viewable! {
    r#runtime impl [] Runtime {
      r#view(value) -> u8 { value.0 }
      view_ref<'r>(value) -> &'r Self { value }
      r#view_mut<'m>(value) -> &'m mut u8 { &mut value.0 }
      view_ref_mut<'m>(value) -> &'m mut Self { value }
    }
  }

  struct ConstMut(u8);

  vitrina::viewable! {
    r#const_mut impl [] ConstMut {
      view(value) -> u8 { value.0 }
      r#view_ref<'r>(value) -> &'r Self { value }
      view_mut<'m>(value) -> &'m mut u8 { &mut value.0 }
      r#view_ref_mut<'m>(value) -> &'m mut Self { value }
    }
  }

  const fn label(value: &ConstRecord<'static>) -> &'static str {
    <<ConstRecord<'static> as ConstViewable>::Viewer>::view(
      &<ConstRecord<'static> as ConstViewable>::VIEWER,
      value,
    )
  }

  const fn optional_label(value: &Option<ConstRecord<'static>>) -> Option<&'static str> {
    <<ConstRecord<'static> as ConstOptionViewable>::OptionViewer>::view(
      &<ConstRecord<'static> as ConstOptionViewable>::OPTION_VIEWER,
      value,
    )
  }

  const fn bump(value: &mut ConstRecord<'static>) -> u8 {
    let inner = <<ConstRecord<'static> as ConstViewableMut>::ViewerMut>::view_mut(
      &<ConstRecord<'static> as ConstViewableMut>::VIEWER_MUT,
      value,
    );
    *inner += 1;
    *inner
  }

  const fn bump_half(value: &mut ConstMut) -> u8 {
    let inner = <<ConstMut as ConstViewableMut>::ViewerMut>::view_mut(
      &<ConstMut as ConstViewableMut>::VIEWER_MUT,
      value,
    );
    *inner += 1;
    *inner
  }

  const LABEL: &str = label(&ConstRecord {
    label: "const",
    value: 1,
  });
  const OPTIONAL: Option<&str> = optional_label(&Some(ConstRecord {
    label: "option",
    value: 2,
  }));
  const MUTATED: u8 = {
    let mut value = ConstRecord {
      label: "mut",
      value: 3,
    };
    bump(&mut value)
  };
  const HALF_MUTATED: u8 = {
    let mut value = ConstMut(4);
    bump_half(&mut value)
  };

  #[test]
  fn raw_modes_and_roles_preserve_projection_behavior() {
    assert_eq!(
      (LABEL, OPTIONAL, MUTATED, HALF_MUTATED),
      ("const", Some("option"), 4, 5)
    );

    let mut value = Some(ConstRecord {
      label: "runtime",
      value: 5,
    });
    let inner = <<ConstRecord<'static> as ConstOptionViewableMut>::OptionViewerMut>::view_mut(
      &<ConstRecord<'static> as ConstOptionViewableMut>::OPTION_VIEWER_MUT,
      &mut value,
    );
    *inner.unwrap() = 6;
    let mut value = value.unwrap();
    assert_eq!(<ConstRecord<'_> as Viewable>::view(&value), "runtime");
    assert_eq!(<ConstRecord<'_> as Viewable>::view_ref(&value).value, 6);
    <ConstRecord<'_> as ViewableMut>::view_ref_mut(&mut value).value = 7;
    assert_eq!(value.value, 7);

    let mut runtime = Runtime(7);
    assert_eq!(<Runtime as Viewable>::view(&runtime), 7);
    assert_eq!(<Runtime as Viewable>::view_ref(&runtime).0, 7);
    *<Runtime as ViewableMut>::view_mut(&mut runtime) = 8;
    assert_eq!(<Runtime as ViewableMut>::view_ref_mut(&mut runtime).0, 8);

    let mut half = ConstMut(9);
    assert_eq!(<ConstMut as Viewable>::view(&half), 9);
    assert_eq!(<ConstMut as Viewable>::view_ref(&half).0, 9);
    *<ConstMut as ViewableMut>::view_mut(&mut half) = 10;
    assert_eq!(<ConstMut as ViewableMut>::view_ref_mut(&mut half).0, 10);
    let mut half = Some(half);
    let inner = <<ConstMut as ConstOptionViewableMut>::OptionViewerMut>::view_mut(
      &<ConstMut as ConstOptionViewableMut>::OPTION_VIEWER_MUT,
      &mut half,
    );
    *inner.unwrap() = 11;
    assert_eq!(half.unwrap().0, 11);
  }
}

mod captured_constructor_field_types {
  #![deny(warnings)]

  use vitrina::View;

  const fn width() -> usize {
    4
  }

  macro_rules! input {
    () => {
      u8
    };
  }

  const fn bytes(value: u8) -> [u8; 4] {
    [value; 4]
  }

  const fn checked(value: u8) -> Result<[u8; 4], &'static str> {
    if value == 0 {
      Err("zero")
    } else {
      Ok(bytes(value))
    }
  }

  const fn init_bytes() -> [u8; 4] {
    [2; 4]
  }

  const fn default_bytes() -> [u8; 4] {
    [3; 4]
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(width: u8)))]
  struct Frame {
    #[view(new(type = input!(), fn = bytes))]
    data: [u8; width()],
    #[view(new(init(value = width)))]
    tag: u8,
  }

  #[derive(View)]
  #[view(
    skip(get), view = none,
    new(args(width: u8)),
    try_new(error = &'static str, args(width: u8)),
    try_new(name = try_const, const, error = &'static str, args(width: u8))
  )]
  struct Paths {
    #[view(
      new(type = input!(), fn = bytes),
      new(ctor = try_new, type = input!(), fn = checked, try),
      new(ctor = try_const, type = input!(), fn = checked, try)
    )]
    data: [u8; width()],
    #[view(new(init(value = width)))]
    tag: u8,
    #[view(new(init = init_bytes))]
    init_path: [u8; width()],
    #[view(default = default_bytes)]
    default_path: [u8; width()],
    #[cfg(test)]
    #[view(default = default_bytes)]
    gated: [u8; width()],
  }

  const OK: Paths = match Paths::try_const(7, 9) {
    Ok(value) => value,
    Err(_) => panic!("unexpected error"),
  };
  const BAD: Result<Paths, &'static str> = Paths::try_const(0, 9);

  #[test]
  fn field_types_resolve_outside_extra_argument_scope() {
    let frame = Frame::new(7, 9);
    assert_eq!((frame.data, frame.tag), ([7; 4], 9));
    for value in [Paths::new(7, 9), Paths::try_new(7, 9).unwrap()] {
      assert_eq!((value.data, value.tag), ([7; 4], 9));
      assert_eq!(
        (value.init_path, value.default_path, value.gated),
        ([2; 4], [3; 4], [3; 4])
      );
    }
    assert_eq!(Paths::try_new(0, 9).err(), Some("zero"));
    assert_eq!(
      (OK.data, OK.tag, OK.init_path, OK.default_path, OK.gated),
      ([7; 4], 9, [2; 4], [3; 4], [3; 4])
    );
    assert!(matches!(BAD, Err("zero")));
  }
}

mod opaque_projection_inputs {
  use super::View;

  trait Family {
    type Arg<X>;
  }

  impl Family for () {
    type Arg<X> = X;
  }

  macro_rules! copied_input {
    () => { impl Copy };
  }

  macro_rules! text_input {
    () => { &'_ str };
  }

  fn width<X>(_: X) -> usize {
    super::record("width");
    core::mem::size_of::<X>()
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(_extra: T::Arg<copied_input!()>, _extra_text: T::Arg<text_input!()>)))]
  struct Packet<T: Family> {
    family: T,
    #[view(
      new(type = T::Arg<copied_input!()>, fn = width),
      set(type = T::Arg<copied_input!()>, fn = width),
      with(type = T::Arg<copied_input!()>, fn = width)
    )]
    copied: usize,
    #[view(
      new(type = T::Arg<text_input!()>, fn = width),
      set(type = T::Arg<text_input!()>, fn = width),
      with(type = T::Arg<text_input!()>, fn = width)
    )]
    text: usize,
  }

  trait MaybeFamily {
    type Arg<X>: ?Sized;
  }

  impl MaybeFamily for () {
    type Arg<X> = X;
  }

  macro_rules! byte_input {
    () => {
      u8
    };
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(bound = "T::Arg<u8>: Sized"))]
  struct Bounded<T: MaybeFamily> {
    family: T,
    #[view(
      new(type = T::Arg<byte_input!()>, fn = width),
      set(type = T::Arg<byte_input!()>, fn = width, bound = "T::Arg<u8>: Sized"),
      with(type = T::Arg<byte_input!()>, fn = width, bound = "T::Arg<u8>: Sized")
    )]
    value: usize,
  }

  #[test]
  fn conversions_and_extra_arguments_accept_opaque_input_projections() {
    let text = String::from("local");
    let mut packet = Packet::<()>::new((), 7_u32, text.as_str(), 9_u16, text.as_str());
    assert_eq!(packet.copied, core::mem::size_of::<u32>());
    assert_eq!(packet.text, core::mem::size_of::<&str>());
    packet.set_copied(3_u16).set_text(text.as_str());
    assert_eq!(packet.copied, core::mem::size_of::<u16>());
    let packet = packet.with_copied(2_u8).with_text(text.as_str());
    assert_eq!(
      (packet.family, packet.copied),
      ((), core::mem::size_of::<u8>())
    );
    assert_eq!(packet.text, core::mem::size_of::<&str>());

    let mut bounded = Bounded::<()>::new((), 1);
    bounded.set_value(2);
    let bounded = bounded.with_value(3);
    assert_eq!(
      (bounded.family, bounded.value),
      ((), core::mem::size_of::<u8>())
    );
  }

  #[derive(Debug, PartialEq, Eq)]
  struct RawError(usize);

  #[derive(Debug, PartialEq, Eq)]
  struct MappedError(usize);

  impl From<RawError> for MappedError {
    fn from(error: RawError) -> Self {
      Self(error.0)
    }
  }

  fn try_width<X>(value: X) -> Result<usize, RawError> {
    let size = width(value);
    if size == 2 {
      Err(RawError(size))
    } else {
      Ok(size)
    }
  }

  fn from_path() -> u8 {
    super::record("path");
    19
  }

  fn default_value() -> u8 {
    super::record("default");
    23
  }

  fn extra_size<T>(seed: u8, value: &T) -> (u8, usize) {
    super::record("extra");
    (seed, core::mem::size_of_val(value))
  }

  #[derive(View)]
  #[view(
    skip(get), view = none,
    new(args(seed: u8, extra: T::Arg<text_input!()>)),
    try_new(error = MappedError, args(seed: u8, extra: T::Arg<text_input!()>))
  )]
  struct Equal<T: Family<Arg<u8> = u8>> {
    family: T,
    #[view(
      new(type = T::Arg<copied_input!()>, fn = width),
      new(ctor = try_new, type = T::Arg<copied_input!()>, fn = try_width, try)
    )]
    width: usize,
    #[view(
      new(type = T::Arg<text_input!()>, fn = width),
      new(ctor = try_new, type = T::Arg<text_input!()>, fn = width)
    )]
    text_width: usize,
    #[view(
      new(init(value = extra_size(seed, &extra))),
      new(ctor = try_new, init(value = extra_size(seed, &extra)))
    )]
    extra_size: (u8, usize),
    #[view(default = from_path)]
    from_path: u8,
    #[view(default(value = default_value()))]
    fallback: u8,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(seed: u8)))]
  struct ConditionalOn<T: Family> {
    family: T,
    #[view(new(type = T::Arg<copied_input!()>, fn = width))]
    width: usize,
    #[view(new(init(value = seed)))]
    seed: u8,
    #[view(default(value = default_value(), fn(attrs(cfg(test)), bound = T: Family<Arg<u8> = u8>)))]
    fallback: u8,
    #[view(default = from_path)]
    from_path: u8,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(seed: u8)))]
  struct ConditionalOff<T: Family> {
    family: T,
    #[view(new(type = T::Arg<copied_input!()>, fn = width))]
    width: usize,
    #[view(new(init(value = seed)))]
    seed: u8,
    #[view(default(value = default_value(), fn(attrs(cfg(not(test))), bound = T: Family<Arg<u8> = u8>)))]
    fallback: u8,
    #[view(default = from_path)]
    from_path: u8,
  }

  #[test]
  fn projected_inputs_survive_equalities_and_builder_forwarding() {
    let text = String::from("local");
    super::EVENTS.with(|events| events.borrow_mut().clear());
    let wide = Equal::<()>::new((), 7_u32, text.as_str(), 5, text.as_str());
    super::EVENTS.with(|events| {
      assert_eq!(
        &*events.borrow(),
        &["width", "width", "extra", "path", "default"]
      )
    });
    assert_eq!(
      (wide.family, wide.width, wide.text_width),
      ((), 4, core::mem::size_of::<&str>())
    );
    assert_eq!(
      (wide.extra_size, wide.from_path, wide.fallback),
      ((5, core::mem::size_of::<&str>()), 19, 23)
    );
    let narrow = Equal::<()>::new((), 7_u16, text.as_str(), 6, text.as_str());
    assert_eq!((narrow.width, narrow.extra_size.0), (2, 6));

    super::EVENTS.with(|events| events.borrow_mut().clear());
    let value = Equal::<()>::try_new((), 7_u32, text.as_str(), 8, text.as_str()).unwrap();
    super::EVENTS.with(|events| {
      assert_eq!(
        &*events.borrow(),
        &["width", "width", "extra", "path", "default"]
      )
    });
    assert_eq!(
      (
        value.width,
        value.extra_size.0,
        value.from_path,
        value.fallback
      ),
      (4, 8, 19, 23)
    );
    super::EVENTS.with(|events| events.borrow_mut().clear());
    assert_eq!(
      Equal::<()>::try_new((), 7_u16, text.as_str(), 8, text.as_str()).err(),
      Some(MappedError(2))
    );
    super::EVENTS.with(|events| assert_eq!(&*events.borrow(), &["width"]));
  }

  mod non_generic {
    use super::{Family, MappedError, View, try_width, width};

    type Input<X> = <S as Family>::Arg<X>;

    macro_rules! self_input {
      () => { <Self as Family>::Arg<impl Copy> };
    }

    #[derive(View)]
    #[view(
      skip(get), view = none,
      new(bound = "Self: Family<Arg<u8> = u8>", args(seed: u8, extra: Input<impl Copy>)),
      try_new(error = MappedError, bound = "Self: Family<Arg<u8> = u8>", args(seed: u8, extra: self_input!()))
    )]
    struct S {
      #[view(
        new(type = Input<impl Copy>, fn = width),
        new(ctor = try_new, type = self_input!(), fn = try_width, try)
      )]
      width: usize,
      #[view(
        new(type = self_input!(), fn = width),
        new(ctor = try_new, type = Input<impl Copy>, fn = width)
      )]
      other: usize,
      #[view(
        new(init(value = (seed, width(extra)))),
        new(ctor = try_new, init(value = (seed, width(extra))))
      )]
      extra: (u8, usize),
    }

    impl Family for S {
      type Arg<X> = X;
    }

    #[test]
    fn aliases_and_whole_type_macros_work_without_item_generics() {
      let value = S::new(7_u32, 8_u16, 9, 1_u32);
      assert_eq!((value.width, value.other, value.extra), (4, 2, (9, 4)));
      let value = S::new(7_u16, 8_u32, 8, 1_u16);
      assert_eq!((value.width, value.other, value.extra), (2, 4, (8, 2)));
      let value = S::try_new(7_u32, 8_u16, 7, 1_u32).unwrap();
      assert_eq!((value.width, value.other, value.extra), (4, 2, (7, 4)));
      assert_eq!(
        S::try_new(7_u16, 8_u32, 6, 1_u16).err(),
        Some(MappedError(2))
      );
    }
  }

  type Input<T, X> = <T as Family>::Arg<X>;

  #[derive(View)]
  #[view(
    skip(get), view = none,
    new(args(seed: u8)),
    try_new(error = MappedError, args(seed: u8))
  )]
  struct Aliased<T: Family<Arg<u8> = u8>> {
    family: T,
    #[view(
      new(type = Input<T, impl Copy>, fn = width),
      new(ctor = try_new, type = Input<T, copied_input!()>, fn = try_width, try)
    )]
    explicit: usize,
    #[view(
      new(type = Input<T, copied_input!()>, fn = width),
      new(ctor = try_new, type = Input<T, impl Copy>, fn = width)
    )]
    opaque: usize,
    #[view(new(init(value = seed)), new(ctor = try_new, init(value = seed)))]
    seed: u8,
  }

  #[test]
  fn aliased_projections_keep_each_anonymous_input_type() {
    let first = Aliased::<()>::new((), 7_u32, 7_u16, 3);
    assert_eq!(
      (first.family, first.explicit, first.opaque, first.seed),
      ((), 4, 2, 3)
    );
    let second = Aliased::<()>::new((), 7_u16, 7_u32, 4);
    assert_eq!((second.explicit, second.opaque, second.seed), (2, 4, 4));
    let value = Aliased::<()>::try_new((), 7_u32, 7_u16, 5).unwrap();
    assert_eq!((value.explicit, value.opaque, value.seed), (4, 2, 5));
    assert_eq!(
      Aliased::<()>::try_new((), 7_u16, 7_u32, 6).err(),
      Some(MappedError(2))
    );
  }

  macro_rules! projected_input {
    () => { T::Arg<impl Copy> };
    ($ty:ty) => { <$ty as Family>::Arg<impl Copy> };
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(seed: u8)))]
  struct MacroProjection<T: Family<Arg<u8> = u8>> {
    family: T,
    #[view(new(type = projected_input!(), fn = width))]
    first: usize,
    #[view(new(type = projected_input!(T), fn = width))]
    second: usize,
    #[view(new(init(value = seed)))]
    seed: u8,
  }

  #[test]
  fn a_type_macro_can_expand_to_the_whole_projection() {
    let value = MacroProjection::<()>::new((), 7_u32, 8_u16, 9);
    assert_eq!(
      (value.family, value.first, value.second, value.seed),
      ((), 4, 2, 9)
    );
  }

  fn make<'a, T: 'a>() -> (Option<T>, &'a ()) {
    (None, &())
  }

  #[derive(View)]
  #[view(
    skip(get), view = none,
    try_new(error = (&'a T, &str), args(_extra: T::Arg<byte_input!()>, _text: &str))
  )]
  struct MixedExplicit<'a, T: Family> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[derive(View)]
  #[view(
    skip(get), view = none,
    try_new(error = (&'a T, &str), args(_extra: T::Arg<byte_input!()>, _text: T::Arg<text_input!()>))
  )]
  struct MixedHidden<'a, T: Family> {
    #[view(default(value = make()))]
    pair: (Option<T>, &'a ()),
  }

  #[test]
  fn mixed_error_retains_named_bounds_with_explicit_and_hidden_inputs() {
    let text = String::from("local");
    let explicit = MixedExplicit::<()>::try_new(1, text.as_str()).unwrap();
    assert!(explicit.pair.0.is_none());
    let hidden = MixedHidden::<()>::try_new(1, text.as_str()).unwrap();
    assert!(hidden.pair.0.is_none());
  }

  #[derive(View)]
  #[view(skip(get), view = none, try_new(error = &T))]
  struct HiddenError<T: Family> {
    family: T,
    #[view(new(ctor = try_new, type = T::Arg<text_input!()>, fn = width))]
    width: usize,
    #[view(default(value = 1))]
    fallback: u8,
  }

  #[test]
  fn hidden_input_lifetime_does_not_escape_into_default_helper() {
    let text = String::from("local");
    let value = HiddenError::<()>::try_new((), text.as_str()).unwrap();
    assert_eq!(
      (value.family, value.width, value.fallback),
      ((), core::mem::size_of::<&str>(), 1)
    );
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(args(width: usize)))]
  struct ExtraShadow<T: Family<Arg<u8> = u8>> {
    family: T,
    #[view(new(type = T::Arg<copied_input!()>, fn = width))]
    converted: usize,
    #[view(new(init(value = width)))]
    captured: usize,
  }

  #[test]
  fn conversion_path_is_isolated_from_an_extra_argument() {
    let value = ExtraShadow::<()>::new((), 7_u32, 17);
    assert_eq!((value.family, value.converted, value.captured), ((), 4, 17));
  }

  macro_rules! borrowed_input {
    ($lifetime:lifetime, $ty:ty) => { &$lifetime $ty };
  }

  fn lifetime_size<'a, U: 'a>() -> usize {
    core::mem::size_of::<&'a U>()
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(bound = "U: 'a"))]
  struct BorrowedOpaque<'a, T: Family, U> {
    family: T,
    #[view(new(type = T::Arg<borrowed_input!('a, U)>, fn = width))]
    width: usize,
    #[view(default(value = core::marker::PhantomData))]
    marker: core::marker::PhantomData<(&'a (), U)>,
    #[view(default(value = lifetime_size::<'a, U>()))]
    fallback: usize,
  }

  #[test]
  fn explicit_bound_supplies_opaque_input_fact_to_default_value() {
    let number = 7_u32;
    let value = BorrowedOpaque::<(), u32>::new((), &number);
    assert_eq!(
      (value.family, value.width, value.fallback),
      (
        (),
        core::mem::size_of::<&u32>(),
        core::mem::size_of::<&u32>()
      )
    );
    let _: core::marker::PhantomData<(&(), u32)> = value.marker;
  }

  #[test]
  fn conditional_default_bounds_work_when_enabled_and_disabled() {
    let enabled = ConditionalOn::<()>::new((), 9_u32, 1);
    assert_eq!(
      (
        enabled.family,
        enabled.width,
        enabled.seed,
        enabled.fallback,
        enabled.from_path
      ),
      ((), 4, 1, 23, 19)
    );
    let disabled = ConditionalOff::<()>::new((), 9_u16, 2);
    assert_eq!(
      (
        disabled.family,
        disabled.width,
        disabled.seed,
        disabled.fallback,
        disabled.from_path
      ),
      ((), 2, 2, 23, 19)
    );
  }
}

mod field_default_lifetimes {
  use core::marker::PhantomData;

  use vitrina::View;

  #[derive(Debug, PartialEq, Eq)]
  struct Slot<'a, T>(PhantomData<(&'a str, T)>);

  impl<T> Default for Slot<'_, T> {
    fn default() -> Self {
      Self(PhantomData)
    }
  }

  #[derive(Debug, PartialEq, Eq)]
  struct HookBox<F: ?Sized, T>(PhantomData<(fn(&F), T)>);

  impl<F: ?Sized, T> Default for HookBox<F, T> {
    fn default() -> Self {
      Self(PhantomData)
    }
  }

  type StaticSlot<T> = Slot<'static, T>;

  fn make<T: Default>() -> T {
    T::default()
  }

  fn parse_seed(raw: u8) -> Result<u8, &'static str> {
    if raw == 0 { Err("zero") } else { Ok(raw + 1) }
  }

  #[derive(View)]
  #[view(
    skip(get),
    view = none,
    new,
    new(name = with_seed, args(seed: u8)),
    try_new(error = &'static str),
    default(fields)
  )]
  struct TwoLifetimesAndSibling<'a, 'b, T> {
    #[view(default)]
    left: Slot<'a, T>,
    #[view(default)]
    right: Slot<'b, T>,
    #[view(default)]
    item: T,
    #[view(default(value = make()))]
    sibling: T,
    #[view(
      default(value = 1_u8),
      new(ctor = with_seed, init(value = seed + 2)),
      new(ctor = try_new, type = u8, fn = parse_seed, try)
    )]
    extra: u8,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct StaticAndDynFn<T>
  where
    HookBox<dyn Fn(&str), T>: Default,
  {
    #[view(default)]
    static_slot: Slot<'static, T>,
    #[view(default)]
    dyn_fn: HookBox<dyn Fn(&str), T>,
    #[view(default)]
    hrtb_fn: HookBox<for<'x> fn(&'x str) -> &'x str, T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default)]
  struct TwoLifetimesDefaultFn<'a, 'b, T> {
    #[view(default(fn))]
    left: Slot<'a, T>,
    #[view(default(fn))]
    right: Slot<'b, T>,
    #[view(default(value = make()))]
    sibling: T,
    #[view(default)]
    item: T,
  }

  const MASK: usize = 5;

  const fn width() -> usize {
    3
  }

  macro_rules! colon_slot {
    ($lt:lifetime : $ty:ty) => {
      &$lt $ty
    };
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct TwoLifetimesAndStaticAlias<'a, 'b, T> {
    #[view(default)]
    left: Slot<'a, T>,
    #[view(default)]
    right: Slot<'b, T>,
    #[view(default)]
    aliased: StaticSlot<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct TwoTupleLifetimes<'a, 'b, T> {
    #[view(default)]
    left: (&'a str, T),
    #[view(default)]
    right: (&'b str, T),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct SingleLifetimeWithSibling<'a, T> {
    #[view(default)]
    first: (&'a str, T),
    #[view(default(value = Some(Default::default())))]
    second: Option<(&'a str, T)>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new)]
  struct SingleRequiredLifetimePlusOneDefault<'a, 'b, T> {
    required: &'a str,
    #[view(default)]
    first: (&'b str, T),
    #[view(default(value = Some(Default::default())))]
    second: Option<(&'b str, T)>,
  }

  #[derive(View)]
  #[view(
    skip(get),
    view = none,
    new(bound = "T: Default"),
    default(fields, bound = "T: Default")
  )]
  struct TwoLifetimesWithBoundedSibling<'a, 'b, T> {
    #[view(default)]
    left: (&'a str, T),
    #[view(default)]
    right: (&'b str, T),
    #[view(default(value = Some(Default::default())))]
    sibling: Option<(&'a str, T)>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct BitwiseArrayLen<'a, T> {
    #[view(default)]
    first: [T; {
      assert!(MASK & 1 == 1);
      1
    }],
    #[view(default)]
    tagged: (&'a str, T),
    #[view(default(value = Some(Default::default())))]
    second: Option<[T; 1]>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new)]
  struct ShadowedConstFnWidth<'a, 'b, T> {
    width: usize,
    #[view(default)]
    left: [Option<&'a T>; width()],
    #[view(default)]
    right: [Option<&'b T>; width()],
  }

  macro_rules! identity_ty {
    ($t:ty) => {
      $t
    };
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct ElidedCallbackReturnWithSibling<'a, T> {
    #[view(default)]
    first: (T, Option<fn(&'a T) -> &T>),
    #[view(default(value = Some(Default::default())))]
    second: Option<(T, Option<fn(&'a T) -> &T>)>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct ElidedDynFnReturnWithSibling<'a, T> {
    #[view(default)]
    first: (T, Option<Box<dyn Fn(&'a T) -> &T + 'a>>),
    #[view(default(value = Some(Default::default())))]
    second: Option<(T, Option<Box<dyn Fn(&'a T) -> &T + 'a>>)>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct DeepNestedFnMacro<T> {
    #[view(default)]
    deep: Option<(
      T,
      identity_ty!(
        fn(
          fn(
            fn(
              fn(
                fn(
                  fn(
                    fn(
                      fn(
                        fn(
                          fn(
                            fn(
                              fn(
                                fn(
                                  fn(
                                    fn(
                                      fn(
                                        fn(
                                          fn(
                                            fn(
                                              fn(fn(fn(fn(fn(fn(fn(fn(fn(fn(fn(fn(fn(u8))))))))))))),
                                            ),
                                          ),
                                        ),
                                      ),
                                    ),
                                  ),
                                ),
                              ),
                            ),
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ),
        )
      ),
    )>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new)]
  struct MacroColonLifetime<'a, 'b, T> {
    anchor: (&'a (), &'b ()),
    #[view(default)]
    left: (colon_slot!('a: str), T),
    #[view(default)]
    right: (colon_slot!('b: str), T),
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct HigherRankedWhere<T>
  where
    HookBox<fn(&str), T>: Default,
  {
    #[view(default(fn))]
    hooks: HookBox<fn(&str), T>,
    #[view(default(value = 1_u8))]
    tag: u8,
  }

  #[test]
  fn lifetime_field_defaults_work_with_sibling_helpers_aliases_and_hrtb_where() {
    let a = TwoLifetimesAndSibling::<u32>::new();
    assert_eq!(
      (a.left, a.right, a.item, a.sibling, a.extra),
      (Slot(PhantomData), Slot(PhantomData), 0, 0, 1)
    );
    let seeded = TwoLifetimesAndSibling::<u32>::with_seed(5);
    assert_eq!(
      (
        seeded.left,
        seeded.right,
        seeded.item,
        seeded.sibling,
        seeded.extra
      ),
      (Slot(PhantomData), Slot(PhantomData), 0, 0, 7)
    );
    let parsed = TwoLifetimesAndSibling::<u32>::try_new(4).unwrap();
    assert_eq!(parsed.extra, 5);
    assert_eq!(
      TwoLifetimesAndSibling::<u32>::try_new(0).err(),
      Some("zero")
    );
    let b: TwoLifetimesAndSibling<'_, '_, u32> = Default::default();
    assert_eq!(
      (b.left, b.right, b.item, b.sibling, b.extra),
      (Slot(PhantomData), Slot(PhantomData), 0, 0, 1)
    );

    let c = TwoLifetimesDefaultFn::<u32>::new();
    assert_eq!(
      (c.left, c.right, c.item, c.sibling),
      (Slot(PhantomData), Slot(PhantomData), 0, 0)
    );
    let d: TwoLifetimesDefaultFn<'_, '_, u32> = Default::default();
    assert_eq!(
      (d.left, d.right, d.item, d.sibling),
      (Slot(PhantomData), Slot(PhantomData), 0, 0)
    );

    let e = TwoLifetimesAndStaticAlias::<u32>::new();
    assert_eq!(
      (e.left, e.right, e.aliased),
      (Slot(PhantomData), Slot(PhantomData), Slot(PhantomData))
    );
    let f: TwoLifetimesAndStaticAlias<'_, '_, u32> = Default::default();
    assert_eq!(
      (f.left, f.right, f.aliased),
      (Slot(PhantomData), Slot(PhantomData), Slot(PhantomData))
    );

    let tup = TwoTupleLifetimes::<u32>::new();
    assert_eq!((tup.left, tup.right), (("", 0), ("", 0)));
    let tup_def: TwoTupleLifetimes<'_, '_, u32> = Default::default();
    assert_eq!((tup_def.left, tup_def.right), (("", 0), ("", 0)));

    let single = SingleLifetimeWithSibling::<u32>::new();
    assert_eq!((single.first, single.second), (("", 0), Some(("", 0))));
    let single_def: SingleLifetimeWithSibling<'_, u32> = Default::default();
    assert_eq!(
      (single_def.first, single_def.second),
      (("", 0), Some(("", 0)))
    );

    let req_single = SingleRequiredLifetimePlusOneDefault::<u32>::new("ok");
    assert_eq!(
      (req_single.required, req_single.first, req_single.second),
      ("ok", ("", 0), Some(("", 0)))
    );

    let bounded = TwoLifetimesWithBoundedSibling::<u32>::new();
    assert_eq!(
      (bounded.left, bounded.right, bounded.sibling),
      (("", 0), ("", 0), Some(("", 0)))
    );
    let bounded_def: TwoLifetimesWithBoundedSibling<'_, '_, u32> = Default::default();
    assert_eq!(
      (bounded_def.left, bounded_def.right, bounded_def.sibling),
      (("", 0), ("", 0), Some(("", 0)))
    );

    let bits = BitwiseArrayLen::<u32>::new();
    assert_eq!(
      (bits.first, bits.tagged, bits.second),
      ([0], ("", 0), Some([0]))
    );
    let bits_def: BitwiseArrayLen<'_, u32> = Default::default();
    assert_eq!(
      (bits_def.first, bits_def.tagged, bits_def.second),
      ([0], ("", 0), Some([0]))
    );

    let shadowed = ShadowedConstFnWidth::<u32>::new(9);
    assert_eq!(shadowed.width, 9);
    assert_eq!(shadowed.left, [None, None, None]);
    assert_eq!(shadowed.right, [None, None, None]);

    let macro_lt = MacroColonLifetime::<u32>::new((&(), &()));
    assert_eq!(
      (macro_lt.anchor, macro_lt.left, macro_lt.right),
      ((&(), &()), ("", 0), ("", 0))
    );

    let cb_ret = ElidedCallbackReturnWithSibling::<u32>::new();
    assert_eq!((cb_ret.first.0, cb_ret.first.1.is_none()), (0, true));
    assert_eq!(
      cb_ret.second.map(|(v, f)| (v, f.is_none())),
      Some((0, true))
    );
    let cb_ret_def: ElidedCallbackReturnWithSibling<'_, u32> = Default::default();
    assert_eq!(
      cb_ret_def.second.map(|(v, f)| (v, f.is_none())),
      Some((0, true))
    );

    let dyn_ret = ElidedDynFnReturnWithSibling::<u32>::new();
    assert_eq!((dyn_ret.first.0, dyn_ret.first.1.is_none()), (0, true));
    assert_eq!(
      dyn_ret.second.map(|(v, f)| (v, f.is_none())),
      Some((0, true))
    );
    let dyn_ret_def: ElidedDynFnReturnWithSibling<'_, u32> = Default::default();
    assert_eq!(
      dyn_ret_def.second.map(|(v, f)| (v, f.is_none())),
      Some((0, true))
    );

    let deep = DeepNestedFnMacro::<u32>::new();
    assert!(deep.deep.is_none());
    let deep_def: DeepNestedFnMacro<u32> = Default::default();
    assert!(deep_def.deep.is_none());

    let g = HigherRankedWhere::<u32>::new();
    assert_eq!((g.hooks, g.tag), (HookBox(PhantomData), 1));
    let h: HigherRankedWhere<u32> = Default::default();
    assert_eq!((h.hooks, h.tag), (HookBox(PhantomData), 1));

    let s = StaticAndDynFn::<u32>::new();
    let (Slot(_), HookBox(_), HookBox(_)) = (s.static_slot, s.dyn_fn, s.hrtb_fn);
    let sd: StaticAndDynFn<u32> = Default::default();
    let (Slot(_), HookBox(_), HookBox(_)) = (sd.static_slot, sd.dyn_fn, sd.hrtb_fn);
  }
}
