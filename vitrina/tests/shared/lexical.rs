#![deny(deprecated)]

use vitrina::View;

mod nongeneric_item_lints {
  use super::View;

  #[deprecated]
  struct Legacy(u8);

  #[allow(deprecated)]
  #[derive(View)]
  #[view(new, view = none, get(by = ref))]
  struct Config {
    value: Legacy,
  }

  #[test]
  #[allow(deprecated)]
  fn item_allowance_reaches_constructor_and_getter_signatures() {
    let config = Config::new(Legacy(11));
    assert_eq!(config.value().0, 11);
  }
}

mod copied_bound_lints {
  use super::View;

  #[deprecated]
  trait Legacy {}

  #[allow(deprecated)]
  impl Legacy for u8 {}

  #[derive(View)]
  #[view(skip(get), view = none, new(bound = T: Legacy, attrs(allow(deprecated))), default)]
  struct Automatic<T> {
    #[view(default)]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(name = make, bound = T: Legacy, attrs(cfg_attr(all(), allow(deprecated)))), default(new = make))]
  struct Explicit<T> {
    #[view(default)]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(bound = T: Legacy, attrs(allow(deprecated))), default(bound = T: r#Legacy))]
  struct RawDefault<T> {
    #[view(default)]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(bound = r#T: r#Legacy, attrs(allow(deprecated))), default(bound = T: Legacy))]
  struct RawConstructor<T> {
    #[view(default)]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, default(fields, bound = T: r#Legacy))]
  struct RawFunction<T> {
    #[view(default(value = None, fn(bound = r#T: Legacy, attrs(allow(deprecated)))))]
    value: Option<T>,
  }

  #[allow(deprecated)]
  #[derive(View)]
  #[view(skip(get), view = none, new(bound = T: Default, attrs(cfg_attr(all(), warn(deprecated)))), default)]
  struct WarnUnderItemAllow<T: Legacy> {
    #[view(default)]
    value: Option<T>,
  }

  #[allow(deprecated)]
  #[derive(View)]
  #[view(skip(get), view = none, new(bound = T: Default, attrs(deny(deprecated))), default)]
  struct DenyUnderItemAllow<T: Legacy> {
    #[view(default)]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(view = none, as_str(bound = u8: Legacy, attrs(allow(deprecated))), display, from_str(bound = u8: Legacy, attrs(allow(deprecated))))]
  enum Choice {
    A,
    B,
  }

  #[test]
  fn delegated_default_and_enum_forms_keep_copied_bound_allowances() {
    assert!(Automatic::<u8>::default().value.is_none());
    assert!(Explicit::<u8>::default().value.is_none());
    assert!(RawDefault::<u8>::default().value.is_none());
    assert!(RawConstructor::<u8>::default().value.is_none());
    assert!(RawFunction::<u8>::default().value.is_none());
    assert!(WarnUnderItemAllow::<u8>::default().value.is_none());
    assert!(DenyUnderItemAllow::<u8>::default().value.is_none());
    assert_eq!(Choice::A.as_str(), "A");
    assert_eq!(Choice::B.to_string(), "B");
    assert!(matches!("B".parse::<Choice>(), Ok(Choice::B)));
    assert!(matches!(Choice::try_from("A"), Ok(Choice::A)));
  }
}

mod field_default_bound_lints {
  use super::View;

  #[deprecated]
  trait Legacy {}

  #[allow(deprecated)]
  impl Legacy for u8 {}

  struct NotLegacy;

  #[derive(View)]
  #[view(skip(get), view = none, new(attrs(allow(deprecated))), default)]
  struct Automatic<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(allow(deprecated)))))]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(name = make, attrs(allow(deprecated))), default(new = make))]
  struct Explicit<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(allow(deprecated)))))]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, default(fields))]
  struct Fields<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(allow(deprecated)))))]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(attrs(cfg(any()), allow(deprecated))), default)]
  struct Fallback<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(allow(deprecated)))))]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, default(fields))]
  struct Enabled<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(cfg(all()), cfg_attr(all(), allow(deprecated))))))]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, default(fields))]
  struct Disabled<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(cfg(any()), allow(deprecated)))))]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(attrs(allow(deprecated))), default)]
  struct EnabledCtor<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(cfg(all()), allow(deprecated)))))]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new, default)]
  struct DisabledCtor<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(cfg(any()), allow(deprecated)))))]
    value: Option<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, default(fields))]
  struct DisabledField<T> {
    #[cfg(any())]
    #[view(default(value = None, fn(bound = T: Legacy, attrs(allow(deprecated)))))]
    value: Option<T>,
    marker: core::marker::PhantomData<T>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, new(const, attrs(allow(deprecated))), default)]
  struct ConstChoice<T> {
    #[view(default(value = None, const, fn(const, bound = T: Legacy, attrs(allow(deprecated)))))]
    value: Option<T>,
  }

  #[test]
  fn default_function_bound_allowances_follow_the_selected_source() {
    assert!(Automatic::<u8>::default().value.is_none());
    assert!(Explicit::<u8>::default().value.is_none());
    assert!(Fields::<u8>::default().value.is_none());
    assert!(Fallback::<u8>::default().value.is_none());
    assert!(Enabled::<u8>::default().value.is_none());
    assert!(Disabled::<NotLegacy>::default().value.is_none());
    assert!(EnabledCtor::<u8>::default().value.is_none());
    assert!(DisabledCtor::<NotLegacy>::default().value.is_none());
    let _ = DisabledField::<NotLegacy>::default();
    assert!(ConstChoice::<NotLegacy>::default().value.is_none());
    assert!(ConstChoice::<u8>::default_value().is_none());
  }
}

mod view_impl_lint_bounds {
  use super::View;

  #[deprecated]
  trait Legacy {}

  #[allow(deprecated)]
  impl Legacy for u8 {}

  #[cfg_attr(all(), allow(deprecated))]
  #[derive(View)]
  #[view(skip(get))]
  struct Inline<T: Legacy> {
    value: T,
  }

  #[cfg_attr(all(), allow(deprecated))]
  #[derive(View)]
  #[view(skip(get))]
  struct Where<T>
  where
    T: Legacy,
  {
    value: T,
  }

  #[cfg_attr(all(), allow(deprecated))]
  #[derive(View)]
  #[view(skip(is))]
  enum InlineEnum<T: Legacy> {
    Value(T),
  }

  #[cfg_attr(all(), allow(deprecated))]
  #[derive(View)]
  #[view(skip(is))]
  enum WhereEnum<T>
  where
    T: Legacy,
  {
    Value(T),
  }

  #[cfg_attr(all(), allow(deprecated))]
  #[derive(View)]
  #[view(new, default(fields))]
  struct WithMethods<T: Legacy + Default> {
    value: T,
  }

  #[cfg_attr(all(), allow(deprecated))]
  #[derive(View)]
  enum EnumWithMethods<T: Legacy> {
    Value(T),
  }

  #[forbid(deprecated)]
  #[derive(View)]
  #[view(new, default(fields))]
  struct DeprecatedField<T: Default> {
    #[deprecated]
    value: T,
  }

  #[deprecated]
  #[forbid(deprecated)]
  #[derive(View)]
  #[view(skip(get))]
  struct Deprecated {
    value: u8,
  }

  #[cfg_attr(all(), deprecated)]
  #[forbid(deprecated)]
  #[derive(View)]
  #[view(skip(get))]
  struct ConditionallyDeprecated {
    value: u8,
  }

  #[test]
  fn item_allowances_cover_view_impl_generic_bounds() {
    let inline = Inline { value: 1_u8 };
    let where_bound = Where { value: 2_u8 };
    let inline_view = <Inline<u8> as vitrina::Viewable>::view(&inline);
    let where_view = <Where<u8> as vitrina::Viewable>::view(&where_bound);
    assert_eq!((inline_view.value, where_view.value), (1, 2));

    let inline_enum = InlineEnum::Value(3_u8);
    let where_enum = WhereEnum::Value(4_u8);
    let InlineEnum::Value(a) = <InlineEnum<u8> as vitrina::Viewable>::view(&inline_enum);
    let WhereEnum::Value(b) = <WhereEnum<u8> as vitrina::Viewable>::view(&where_enum);
    assert_eq!((*a, *b), (3, 4));

    let value = WithMethods::new(7_u8);
    assert_eq!(value.value(), 7);
    assert_eq!(WithMethods::<u8>::default().value(), 0);
    assert!(EnumWithMethods::Value(8_u8).is_value());
  }

  #[test]
  #[allow(deprecated)]
  fn deprecated_items_keep_their_self_use_guard() {
    let plain = Deprecated { value: 5 };
    let conditional = ConditionallyDeprecated { value: 6 };
    assert_eq!(<Deprecated as vitrina::Viewable>::view(&plain).value, 5);
    assert_eq!(
      <ConditionallyDeprecated as vitrina::Viewable>::view(&conditional).value,
      6
    );
    assert_eq!(DeprecatedField::new(7_u8).value(), 7);
    assert_eq!(DeprecatedField::<u8>::default().value(), 0);
  }

  #[deny(non_camel_case_types)]
  mod deprecated_lowercase_generic {
    use super::View;

    #[deprecated]
    #[allow(non_camel_case_types)]
    #[derive(View)]
    #[view(new)]
    struct Old<t>(t);

    #[test]
    #[allow(deprecated)]
    fn item_lints_survive_the_deprecated_self_use_guard() {
      let old = Old::new(9_u8);
      assert_eq!(old.inner(), 9);
      assert_eq!(<Old<u8> as vitrina::Viewable>::view(&old).0, 9);
    }
  }
}

mod presets {
  pub struct Config;

  impl Config {
    pub const LIMIT: usize = 64;
  }
}

mod grouped {
  #[allow(non_snake_case)]
  pub mod Config {
    pub const LIMIT: usize = 64;
  }
}

macro_rules! import_defaults {
  () => {
    use self::presets::Config;
  };
}

#[deprecated]
#[derive(View)]
#[view(default(fields), view = none)]
struct Config {
  #[view(default(value = { import_defaults!(); Config::LIMIT }))]
  imported_by_macro: usize,
  #[view(default(value = { use core::cmp::*; max(0, Self::LIMIT) }))]
  unrelated_glob: usize,
  #[view(default(value = { use self::presets::*; Config::LIMIT }))]
  shadowing_glob: usize,
  #[view(default(value = { use self::grouped::Config::{self}; Config::LIMIT }))]
  grouped_import: usize,
}

#[allow(deprecated)]
impl Config {
  const LIMIT: usize = 8;
}

#[test]
#[allow(deprecated)]
fn deprecated_types_use_rusts_lexical_resolution() {
  let _preset = presets::Config;
  let value = Config::default();
  assert_eq!(value.imported_by_macro, 64);
  assert_eq!(value.imported_by_macro, presets::Config::LIMIT);
  assert_eq!(value.unrelated_glob, 8);
  assert_eq!(value.unrelated_glob, Config::LIMIT);
  assert_eq!(value.shadowing_glob, 64);
  assert_eq!(value.grouped_import, 64);
  assert_eq!(value.grouped_import, grouped::Config::LIMIT);
}

mod deprecated_enum_variant_import {
  use super::View;

  trait Enabled<const N: u8> {}

  #[deprecated]
  #[allow(deprecated)]
  #[derive(View)]
  #[view(view = none, skip(is), as_str(bound = Self: Enabled<{ use Mode::Write; Write as u8 + Mode::N }>))]
  enum Mode {
    Read,
    Write,
  }

  #[allow(deprecated)]
  impl Mode {
    const N: u8 = 1;
  }

  #[allow(deprecated)]
  impl Enabled<2> for Mode {}

  fn assert_enabled<T: Enabled<2>>() {}

  #[test]
  #[allow(deprecated)]
  fn variant_import_and_associated_const_resolve_to_the_enum() {
    assert_enabled::<Mode>();
    assert_eq!(Mode::N, 1);
    assert_eq!(Mode::Read.as_str(), "Read");
    assert_eq!(Mode::Write.as_str(), "Write");
  }
}

#[deprecated]
#[derive(View)]
#[view(default(fields), view = none)]
struct Node(#[view(skip, default(value = Some(Box::new(Self(None)))))] Option<Box<Self>>);

#[test]
#[allow(deprecated)]
fn deprecated_tuple_constructor_is_usable_in_a_default() {
  let node = Node::default();
  assert!(node.0.unwrap().0.is_none());
}

mod tuple_ctor_by_value {
  use super::View;

  #[allow(non_snake_case, deprecated)]
  struct Factory {
    Bits: fn(u8) -> Bits,
  }

  impl Factory {
    #[allow(deprecated)]
    fn call(self, value: u8) -> u8 {
      (self.Bits)(value).0
    }
  }

  #[deprecated]
  #[derive(View)]
  #[view(skip(get), view = none, new, new(name = factory), default(fields))]
  struct Bits(
    #[view(
      default(value = !Self(0)),
      new(ctor = new, init(value = -Self(7))),
      new(ctor = factory, init(value = #[allow(deprecated)] { Factory::call(Factory { Bits }, 4) })),
    )]
    u8,
  );

  #[allow(deprecated)]
  impl core::ops::Not for Bits {
    type Output = u8;

    fn not(self) -> Self::Output {
      !self.0
    }
  }

  #[allow(deprecated)]
  impl core::ops::Neg for Bits {
    type Output = u8;

    fn neg(self) -> Self::Output {
      self.0.wrapping_neg()
    }
  }

  #[test]
  #[allow(deprecated)]
  fn default_and_constructors_use_the_tuple_constructor() {
    assert_eq!(Bits::default().0, 255);
    assert_eq!(Bits::new().0, 249);
    assert_eq!(Bits::factory().0, 4);
  }
}

mod tuple_ctor_with_cfg_argument {
  use super::View;

  #[deprecated]
  #[derive(View)]
  #[view(skip(get), view = none, new, new(name = paired), new(name = nested), default(fields))]
  struct Bits(
    #[view(
      default(value = build(#[cfg(test)] #[allow(unused)] Self, 7)),
      new(ctor = new, init(value = build(#[allow(unused)] #[cfg(test)] Self, 8))),
      new(ctor = paired, init(value = build(#[cfg(not(test))] Self, #[r#cfg(test)] Self, 9))),
      new(ctor = nested, init(value = build(#[cfg_attr(test, cfg_attr(test, cfg(test), allow(unused)))] Self, 10))),
    )]
    u8,
  );

  #[allow(deprecated)]
  fn build(ctor: fn(u8) -> Bits, value: u8) -> u8 {
    ctor(value).0
  }

  #[test]
  #[allow(deprecated)]
  fn cfg_arguments_keep_the_tuple_constructor() {
    assert_eq!(build(Bits, 1), 1);
    assert_eq!(Bits::default().0, 7);
    assert_eq!(Bits::new().0, 8);
    assert_eq!(Bits::paired().0, 9);
    assert_eq!(Bits::nested().0, 10);
  }
}

mod tuple_ctor_in_lint_scope {
  use super::View;

  #[deprecated]
  #[derive(View)]
  #[view(skip(get), view = none, new, new(name = expected), default(fields))]
  struct Bits(
    #[view(
      default(value = read(#[cfg_attr(not(test), deny(deprecated))] pass(Self(7)))),
      new(ctor = new, init(value = read(#[cfg_attr(not(test), expect(deprecated))] pass(Self(8))))),
      new(ctor = expected, init(value = read(#[expect(deprecated)] pass(Bits(9))))),
    )]
    u8,
  );

  #[allow(deprecated)]
  fn pass(value: Bits) -> Bits {
    value
  }

  #[allow(deprecated)]
  fn read(value: Bits) -> u8 {
    value.0
  }

  #[test]
  #[allow(deprecated)]
  fn inactive_lints_and_active_expect_keep_their_scope() {
    assert_eq!(read(pass(Bits(1))), 1);
    assert_eq!(Bits::default().0, 7);
    assert_eq!(Bits::new().0, 8);
    assert_eq!(Bits::expected().0, 9);
  }
}

mod tuple_ctor_conditions_and_assignments {
  use super::View;

  #[deprecated]
  #[derive(View)]
  #[view(skip(get), view = none, default(fields))]
  struct Bits(#[view(default(value = if set(Self(1)) { 7 } else { 0 }))] u8);

  #[allow(deprecated)]
  fn set(value: Bits) -> bool {
    value.0 != 0
  }

  #[deprecated]
  #[derive(View)]
  #[view(skip(get), view = none, new(args(out: &mut Self)))]
  struct Mark(#[view(new(init(value = (*out = Self(((), 9)), 3))))] ((), u8));

  #[test]
  #[allow(deprecated)]
  fn conditions_and_assignment_values_call_the_tuple_constructor() {
    assert!(!set(Bits(0)));
    assert!(set(Bits(1)));
    assert_eq!(Bits::default().0, 7);
    let mut original = Mark(((), 0));
    let created = Mark::new(&mut original);
    assert_eq!((original.0.1, created.0.1), (9, 3));
  }
}

mod tuple_ctor_in_projection {
  use super::View;

  #[deprecated]
  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct Bits(#[view(default(value = split(Self(7)).0), new(init(value = split(Self(8)).0)))] u8);

  #[allow(deprecated)]
  fn split(value: Bits) -> (u8, u8) {
    (value.0, 0)
  }

  #[test]
  #[allow(deprecated)]
  fn projected_call_arguments_keep_the_tuple_constructor() {
    assert_eq!(split(Bits(1)).0, 1);
    assert_eq!(Bits::default().0, 7);
    assert_eq!(Bits::new().0, 8);
  }

  mod conditional {
    use super::View;

    #[deprecated]
    #[derive(View)]
    #[view(skip(get), view = none, new, default(fields))]
    struct Bits(
      #[view(default(value = (if ready() { split(Self(7)) } else { (0, 0) }).0), new(init(value = ({ split(Self(8)) }).0)))]
       u8,
    );

    fn ready() -> bool {
      true
    }

    #[allow(deprecated)]
    fn split(value: Bits) -> (u8, u8) {
      (value.0, 0)
    }

    #[test]
    #[allow(deprecated)]
    fn projected_conditionals_and_blocks_preserve_call_arguments() {
      assert!(ready());
      assert_eq!(split(Bits(1)).0, 1);
      assert_eq!(Bits::default().0, 7);
      assert_eq!(Bits::new().0, 8);
    }
  }
}

mod tuple_ctor_in_match {
  use super::View;

  #[deprecated]
  #[derive(View)]
  #[view(skip(get), view = none, new, default(fields))]
  struct Bits(
    #[view(
      default(value = match check(Self(1)) { true => 7, false => 0 }),
      new(init(value = (match check(Self(1)) { true => (8, 0), false => (0, 0) }).0)),
    )]
    u8,
  );

  #[allow(deprecated)]
  fn check(value: Bits) -> bool {
    value.0 != 0
  }

  #[test]
  #[allow(deprecated)]
  fn match_scrutinees_preserve_value_arguments() {
    assert!(check(Bits(1)));
    assert!(!check(Bits(0)));
    assert_eq!(Bits::default().0, 7);
    assert_eq!(Bits::new().0, 8);
  }
}

#[allow(deprecated)]
mod promoted {
  use super::View;

  #[deprecated]
  #[derive(View)]
  #[view(default(fields), view = none)]
  struct Promoted(
    #[view(skip)] u32,
    #[view(skip, default(value = Some(&Promoted(1, None, None))))] Option<&'static Promoted>,
    #[view(skip, default(value = Some(Promoted(2, None, None).borrowed())))]
    Option<&'static Promoted>,
  );

  impl Promoted {
    fn borrowed(&self) -> &Self {
      self
    }
  }

  #[test]
  fn borrowed_tuple_constructor_keeps_temporary_promotion() {
    let value = Promoted::default();
    assert_eq!(value.borrowed().0, 0);
    assert_eq!(value.1.unwrap().0, 1);
    assert_eq!(value.2.unwrap().0, 2);
  }

  #[deprecated]
  #[derive(View)]
  #[view(default(fields), view = none)]
  struct MatchPromoted(
    #[view(skip, default(value = match Some(MatchPromoted(None)) { Some(ref value) => Some(value), None => panic!() }))]
     Option<&'static MatchPromoted>,
  );

  #[test]
  fn borrowed_match_pattern_keeps_temporary_promotion() {
    let value = MatchPromoted::default();
    assert!(value.0.unwrap().0.is_none());
  }
}

#[deprecated]
#[derive(View)]
#[view(default(fields), view = none)]
struct Callable(
  #[view(
    skip,
    default(value = {
      #[allow(non_snake_case, dead_code)]
      fn Callable() {}
      let owned = String::from("data");
      let mut count = 0;
      #[allow(non_snake_case)]
      let mut Callable = |n| {
        count += n;
        owned.len() + count
      };
      let _ = Callable(1);
      Callable(2)
    })
  )]
  usize,
);

#[test]
#[allow(deprecated)]
fn shadowing_fn_mut_is_not_moved() {
  assert_eq!(Callable::default().0, 7);
}

#[deprecated]
#[allow(explicit_outlives_requirements)]
#[derive(View)]
#[view(new, view = none)]
struct LifetimeNode<'a, T: ?Sized + 'a> {
  value: &'a T,
  #[view(new(init(value = {
    struct LifetimeNode<U: ?Sized>(core::marker::PhantomData<U>);
    let _: Option<&LifetimeNode<dyn core::fmt::Debug>> = None;
    3
  })))]
  number: usize,
}

#[test]
#[allow(deprecated)]
fn nested_type_keeps_its_own_generic_parameters() {
  let node = LifetimeNode::new(&42);
  assert_eq!(*node.value, 42);
  assert_eq!(node.number, 3);
}

#[deprecated]
#[allow(deprecated)]
#[derive(View)]
#[view(skip(get), view = none)]
struct Borrowed<'a>(#[view(get(name = borrow, type = Borrowed<'_>, fn = Borrowed, const))] &'a u8);

#[test]
#[allow(deprecated)]
fn deprecated_tuple_constructor_can_be_a_pinned_view() {
  let value = 42;
  let wrapped = Borrowed(&value);
  assert_eq!(*wrapped.borrow().0, 42);
}

#[forbid(type_alias_bounds)]
mod object_lifetime_defaults {
  use super::View;

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  #[derive(View)]
  #[view(new, view = none)]
  struct InlineNode<'a, T: ?Sized + 'a> {
    value: &'a T,
    #[view(new(init(value = {
      #[allow(deprecated)]
      fn apply<'t>(x: &'t &'t u8) -> InlineNode<'t, dyn core::fmt::Debug> {
        InlineNode { value: x, number: usize::from(**x) }
      }
      let data = 21_u8;
      let reference = &data;
      #[allow(deprecated)]
      let node = apply(&reference);
      #[allow(deprecated)]
      { node.number }
    })))]
    number: usize,
  }

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  #[derive(View)]
  #[view(new, view = none)]
  struct WhereNode<'a, T>
  where
    T: ?Sized + 'a,
  {
    value: &'a T,
    #[view(new(init(value = {
      #[allow(deprecated)]
      fn apply<'t>(x: &'t &'t u8) -> WhereNode<'t, dyn core::fmt::Debug> {
        WhereNode { value: x, number: usize::from(**x) }
      }
      let data = 34_u8;
      let reference = &data;
      #[allow(deprecated)]
      let node = apply(&reference);
      #[allow(deprecated)]
      { node.number }
    })))]
    number: usize,
  }

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  #[derive(View)]
  #[view(view = none)]
  enum Choice<'a, T: ?Sized + 'a> {
    Value(&'a T),
  }

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  #[derive(View)]
  #[view(new, view = none)]
  struct SizedNode<'a, T: 'a> {
    value: &'a T,
    #[view(new(init(value = Self::LIMIT)))]
    number: usize,
  }

  #[allow(deprecated, explicit_outlives_requirements)]
  impl<'a, T: 'a> SizedNode<'a, T> {
    const LIMIT: usize = 64;
  }

  #[test]
  #[allow(deprecated)]
  fn nominal_defaults_follow_non_static_arguments() {
    let value = 7_u8;
    let inline = InlineNode::new(&value);
    let where_bound = WhereNode::new(&value);
    assert_eq!((*inline.value, inline.number), (7, 21));
    assert_eq!((*where_bound.value, where_bound.number), (7, 34));
  }

  #[test]
  #[allow(deprecated)]
  fn sized_parameters_keep_lexical_self_paths() {
    let value = 7_u8;
    let node = SizedNode::new(&value);
    assert_eq!((*node.value, node.number), (7, SizedNode::<u8>::LIMIT));
    assert_eq!(node.number, 64);
  }

  #[test]
  #[allow(deprecated)]
  fn enum_methods_work_with_a_parameter_lifetime_default() {
    let value = 7_u8;
    let choice = Choice::Value(&value);
    assert!(choice.is_value());
    let Choice::Value(value) = choice;
    assert_eq!(*value, 7);
  }
}

#[allow(unused_parens, explicit_outlives_requirements)]
#[forbid(type_alias_bounds)]
mod opaque_object_defaults {
  use super::View;

  macro_rules! object {
    () => { dyn core::fmt::Debug };
  }
  macro_rules! plain {
    () => {
      u8
    };
  }
  macro_rules! id {
    ($ty:ty) => {
      $ty
    };
  }
  macro_rules! opaque {
    ($lt:lifetime) => { impl core::fmt::Debug + $lt };
  }

  #[deprecated]
  #[allow(deprecated)]
  #[derive(View)]
  #[view(view = none, get(by = ref, const))]
  struct ParenNode<'a, T: ?Sized>
  where
    (T): 'a,
  {
    data: &'a T,
    next: Option<Box<ParenNode<'a, dyn core::fmt::Debug>>>,
  }

  #[deprecated]
  #[allow(deprecated)]
  #[derive(View)]
  #[view(
    new(args(_argument: MacroNode<'a, opaque!('a)>)),
    view = none,
    get(by = ref, const)
  )]
  struct MacroNode<'a, T: ?Sized + 'a> {
    data: &'a T,
    next: Option<Box<MacroNode<'a, object!()>>>,
    same: Option<Box<MacroNode<'a, id!(T)>>>,
    plain: Option<Box<MacroNode<'a, plain!()>>>,
  }

  #[test]
  #[allow(deprecated)]
  fn parenthesized_bound_and_macro_arguments_keep_borrowed_lifetimes() {
    let number = 9_u8;
    let reference = &number;
    let nested = ParenNode {
      data: &reference as &dyn core::fmt::Debug,
      next: None,
    };
    let parent = ParenNode {
      data: &number,
      next: Some(Box::new(nested)),
    };
    assert_eq!(**parent.data(), 9);
    assert!(parent.next().is_some());

    let nested = MacroNode {
      data: &reference as &dyn core::fmt::Debug,
      next: None,
      same: None,
      plain: None,
    };
    let argument = MacroNode {
      data: &number,
      next: None,
      same: None,
      plain: None,
    };
    let parent = MacroNode::new(&number, Some(Box::new(nested)), None, None, argument);
    assert_eq!(**parent.data(), 9);
    assert!(parent.next().is_some());
    assert!(parent.same().is_none());
    assert!(parent.plain().is_none());
  }
}

mod fallible_constructor_coercion {
  #![deny(warnings)]

  use super::View;
  use core::sync::atomic::{AtomicUsize, Ordering};

  static DROPS: AtomicUsize = AtomicUsize::new(0);
  static COERCIONS: AtomicUsize = AtomicUsize::new(0);

  struct Choice;
  static CHOICE: Choice = Choice;

  impl core::ops::Deref for Choice {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
      COERCIONS.fetch_add(1, Ordering::SeqCst);
      if DROPS.load(Ordering::SeqCst) == 0 {
        &[1]
      } else {
        &[2]
      }
    }
  }

  struct RawError(u8);

  #[derive(Debug, PartialEq, Eq)]
  struct MappedError(u8);

  impl From<RawError> for MappedError {
    fn from(error: RawError) -> Self {
      Self(error.0)
    }
  }

  fn convert(value: u8) -> Result<&'static Choice, RawError> {
    if value == 0 {
      Err(RawError(7))
    } else {
      Ok(&CHOICE)
    }
  }

  struct Callable(fn(u8) -> Result<&'static Choice, RawError>);

  impl core::ops::Deref for Callable {
    type Target = fn(u8) -> Result<&'static Choice, RawError>;

    fn deref(&self) -> &Self::Target {
      &self.0
    }
  }

  impl Drop for Callable {
    fn drop(&mut self) {
      DROPS.fetch_add(1, Ordering::SeqCst);
    }
  }

  const CALLABLE: Callable = Callable(convert);

  #[derive(View)]
  #[view(skip(get), view = none, try_new(error = MappedError))]
  struct Value {
    #[view(new(ctor = try_new, type = u8, fn = CALLABLE, try))]
    tag: &'static [u8],
  }

  #[test]
  fn coercion_precedes_callable_drop_and_errors_convert() {
    DROPS.store(0, Ordering::SeqCst);
    COERCIONS.store(0, Ordering::SeqCst);
    let value = Value::try_new(1).unwrap();
    assert_eq!(value.tag, &[1]);
    assert_eq!(COERCIONS.load(Ordering::SeqCst), 1);
    assert_eq!(DROPS.load(Ordering::SeqCst), 1);

    DROPS.store(0, Ordering::SeqCst);
    COERCIONS.store(0, Ordering::SeqCst);
    assert!(matches!(Value::try_new(0), Err(MappedError(7))));
    assert_eq!(COERCIONS.load(Ordering::SeqCst), 0);
    assert_eq!(DROPS.load(Ordering::SeqCst), 1);
  }
}

#[forbid(clippy::match_single_binding)]
mod setter_inference {
  use super::View;

  trait Pick {
    fn pick(self) -> Self;
  }

  impl Pick for &'static [u8] {
    fn pick(self) -> Self {
      &[1]
    }
  }

  impl Pick for &'static [u8; 1] {
    fn pick(self) -> Self {
      &[2]
    }
  }

  fn convert<T: Pick>(value: T) -> T {
    value.pick()
  }

  fn try_convert<T: Pick>(value: T) -> Result<T, ()> {
    if core::mem::size_of::<T>() == 0 {
      Err(())
    } else {
      Ok(value.pick())
    }
  }

  static INPUT: [u8; 1] = [0];

  #[derive(View)]
  #[view(view = none)]
  struct Ordinary {
    #[view(setter(type = &'static [u8; 1], fn = convert), with(type = &'static [u8; 1], fn = convert))]
    plain: &'static [u8],
    #[view(optional, setter(type = &'static [u8; 1], fn = convert), with(type = &'static [u8; 1], fn = convert))]
    optional: Option<&'static [u8]>,
  }

  #[derive(View)]
  #[view(view = none)]
  struct FieldDeprecated {
    #[cfg_attr(test, deprecated)]
    #[view(setter(type = &'static [u8; 1], fn = convert), with(type = &'static [u8; 1], fn = convert))]
    plain: &'static [u8],
    #[deprecated]
    #[view(optional, setter(type = &'static [u8; 1], fn = convert), with(type = &'static [u8; 1], fn = convert))]
    optional: Option<&'static [u8]>,
  }

  #[deprecated]
  #[derive(View)]
  #[view(view = none)]
  struct ItemDeprecated {
    #[view(setter(type = &'static [u8; 1], fn = convert), with(type = &'static [u8; 1], fn = convert))]
    plain: &'static [u8],
    #[view(optional, setter(type = &'static [u8; 1], fn = convert), with(type = &'static [u8; 1], fn = convert))]
    optional: Option<&'static [u8]>,
  }

  #[derive(View)]
  #[view(view = none)]
  struct FalliblePick {
    #[deprecated]
    #[view(setter(type = &'static [u8; 1], fn = try_convert, try, error = ()), with(type = &'static [u8; 1], fn = try_convert, try, error = ()))]
    plain: &'static [u8],
    #[cfg_attr(not(test), deprecated)]
    #[view(optional, setter(type = &'static [u8; 1], fn = try_convert, try, error = ()), with(type = &'static [u8; 1], fn = try_convert, try, error = ()))]
    optional: Option<&'static [u8]>,
  }

  #[derive(View)]
  #[view(skip(get), view = none, try_new(error = ()))]
  struct FallibleConstructor {
    #[view(new(ctor = try_new, type = &'static [u8; 1], fn = try_convert, try))]
    plain: &'static [u8],
  }

  #[test]
  #[allow(deprecated)]
  fn set_and_with_choose_the_same_storage_type() {
    let slice: &'static [u8] = &INPUT;
    assert_eq!(convert(slice), &[1]);
    assert_eq!(convert(&INPUT), &[2]);
    assert_eq!(FallibleConstructor::try_new(&INPUT).unwrap().plain, &[2]);

    let mut ordinary = Ordinary {
      plain: &[],
      optional: None,
    };
    ordinary.set_plain(&INPUT);
    ordinary.set_optional(&INPUT);
    assert_eq!(ordinary.plain, &[1]);
    assert_eq!(ordinary.optional, Some(&[1][..]));
    let ordinary = ordinary.with_plain(&INPUT).with_optional(&INPUT);
    assert_eq!(ordinary.plain, &[1]);
    assert_eq!(ordinary.optional, Some(&[1][..]));

    let mut field = FieldDeprecated {
      plain: &[],
      optional: None,
    };
    field.set_plain(&INPUT);
    field.set_optional(&INPUT);
    assert_eq!(field.plain, &[1]);
    assert_eq!(field.optional, Some(&[1][..]));
    let field = field.with_plain(&INPUT).with_optional(&INPUT);
    assert_eq!(field.plain, &[1]);
    assert_eq!(field.optional, Some(&[1][..]));

    let mut item = ItemDeprecated {
      plain: &[],
      optional: None,
    };
    item.set_plain(&INPUT);
    item.set_optional(&INPUT);
    assert_eq!(item.plain, &[1]);
    assert_eq!(item.optional, Some(&[1][..]));
    let item = item.with_plain(&INPUT).with_optional(&INPUT);
    assert_eq!(item.plain, &[1]);
    assert_eq!(item.optional, Some(&[1][..]));

    let mut fallible = FalliblePick {
      plain: &[],
      optional: None,
    };
    fallible.set_plain(&INPUT).unwrap();
    fallible.set_optional(&INPUT).unwrap();
    assert_eq!(fallible.plain, &[2]);
    assert_eq!(fallible.optional, Some(&[2][..]));
    let fallible = fallible
      .with_plain(&INPUT)
      .unwrap()
      .with_optional(&INPUT)
      .unwrap();
    assert_eq!(fallible.plain, &[2]);
    assert_eq!(fallible.optional, Some(&[2][..]));
  }

  #[deprecated]
  struct Legacy(u8);

  #[allow(deprecated)]
  fn from_num(value: u8) -> Legacy {
    Legacy(value)
  }

  #[derive(View)]
  #[view(skip(get), view = none)]
  struct LegacyField {
    #[deprecated]
    #[allow(deprecated)]
    #[view(setter(type = u8, fn = from_num))]
    value: Legacy,
  }

  #[test]
  #[allow(deprecated)]
  fn localized_type_guard_accepts_a_deprecated_storage_type() {
    let mut value = LegacyField { value: Legacy(0) };
    value.set_value(7);
    assert_eq!(value.value.0, 7);
  }

  const fn increment(value: u32) -> u32 {
    value + 1
  }

  #[repr(C, packed)]
  #[derive(View)]
  #[view(skip(get), view = none)]
  struct Packed {
    #[deprecated]
    #[view(setter(type = u32, fn = increment, const), with(type = u32, fn = increment, const))]
    value: u32,
  }

  #[allow(deprecated)]
  const fn packed_value() -> Packed {
    let mut value = Packed { value: 0 };
    value.set_value(1);
    value.with_value(2)
  }

  const PACKED: Packed = packed_value();

  #[test]
  #[allow(deprecated)]
  fn packed_const_set_and_with_keep_value_assignment() {
    let value = PACKED.value;
    assert_eq!(value, 3);
  }

  static ORDER: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
  static PANIC_ON_CALL_DROP: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);

  fn record(event: usize) {
    use core::sync::atomic::Ordering;
    let previous = ORDER.load(Ordering::SeqCst);
    ORDER.store(previous * 10 + event, Ordering::SeqCst);
  }

  struct Tracked(u8);

  impl Drop for Tracked {
    fn drop(&mut self) {
      record(2);
    }
  }

  fn tracked(value: u8) -> Tracked {
    record(1);
    Tracked(value)
  }

  struct DroppingCall(fn(u8) -> Tracked);

  impl core::ops::Deref for DroppingCall {
    type Target = fn(u8) -> Tracked;

    fn deref(&self) -> &Self::Target {
      &self.0
    }
  }

  impl core::ops::DerefMut for DroppingCall {
    fn deref_mut(&mut self) -> &mut Self::Target {
      &mut self.0
    }
  }

  fn drop_callable() {
    record(3);
    assert!(
      !PANIC_ON_CALL_DROP.swap(false, core::sync::atomic::Ordering::SeqCst),
      "callable drop"
    );
  }

  impl Drop for DroppingCall {
    fn drop(&mut self) {
      drop_callable();
    }
  }

  const DROP_CALL: DroppingCall = DroppingCall(tracked);

  struct RawError;

  #[derive(Debug, PartialEq, Eq)]
  struct MappedError;

  impl From<RawError> for MappedError {
    fn from(_: RawError) -> Self {
      Self
    }
  }

  fn tracked_result(value: u8) -> Result<Tracked, RawError> {
    record(1);
    if value == 0 {
      Err(RawError)
    } else {
      Ok(Tracked(value))
    }
  }

  struct FallibleCall(fn(u8) -> Result<Tracked, RawError>);

  impl core::ops::Deref for FallibleCall {
    type Target = fn(u8) -> Result<Tracked, RawError>;

    fn deref(&self) -> &Self::Target {
      &self.0
    }
  }

  impl Drop for FallibleCall {
    fn drop(&mut self) {
      drop_callable();
    }
  }

  const FALLIBLE_CALL: FallibleCall = FallibleCall(tracked_result);

  #[derive(View)]
  #[view(skip(get), view = none)]
  struct Ordered {
    #[deprecated]
    #[view(setter(type = u8, fn = tracked), with(type = u8, fn = tracked))]
    value: Tracked,
  }

  #[derive(View)]
  #[view(skip(get), view = none)]
  struct CallableOrder {
    #[deprecated]
    #[view(
      setter(type = u8, fn = DROP_CALL), with(type = u8, fn = DROP_CALL),
      setter(name = try_set_plain, type = u8, fn = FALLIBLE_CALL, try, error = MappedError),
      with(name = try_with_plain, type = u8, fn = FALLIBLE_CALL, try, error = MappedError),
    )]
    plain: Tracked,
    #[deprecated]
    #[view(
      optional, setter(type = u8, fn = DROP_CALL), with(type = u8, fn = DROP_CALL),
      setter(name = try_set_option, type = u8, fn = FALLIBLE_CALL, try, error = MappedError),
      with(name = try_with_option, type = u8, fn = FALLIBLE_CALL, try, error = MappedError),
    )]
    option: Option<Tracked>,
    #[cfg_attr(not(test), deprecated)]
    #[view(
      setter(type = u8, fn = DROP_CALL), with(type = u8, fn = DROP_CALL),
      setter(name = try_set_inactive_plain, type = u8, fn = FALLIBLE_CALL, try, error = MappedError),
      with(name = try_with_inactive_plain, type = u8, fn = FALLIBLE_CALL, try, error = MappedError),
    )]
    inactive_plain: Tracked,
    #[cfg_attr(not(test), deprecated)]
    #[view(
      optional, setter(type = u8, fn = DROP_CALL), with(type = u8, fn = DROP_CALL),
      setter(name = try_set_inactive_option, type = u8, fn = FALLIBLE_CALL, try, error = MappedError),
      with(name = try_with_inactive_option, type = u8, fn = FALLIBLE_CALL, try, error = MappedError),
    )]
    inactive_option: Option<Tracked>,
  }

  #[test]
  #[allow(deprecated)]
  fn conversion_precedes_replacing_the_old_value() {
    use core::sync::atomic::Ordering;
    let mut value = Ordered { value: Tracked(0) };
    ORDER.store(0, Ordering::SeqCst);
    value.set_value(7);
    assert_eq!(ORDER.load(Ordering::SeqCst), 12);
    assert_eq!(value.value.0, 7);
    ORDER.store(0, Ordering::SeqCst);
    let value = value.with_value(9);
    assert_eq!(ORDER.load(Ordering::SeqCst), 12);
    assert_eq!(value.value.0, 9);
    drop(value);

    let mut value = CallableOrder {
      plain: Tracked(0),
      option: Some(Tracked(0)),
      inactive_plain: Tracked(0),
      inactive_option: Some(Tracked(0)),
    };
    ORDER.store(0, Ordering::SeqCst);
    value.set_plain(1);
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.plain.0, 1);
    ORDER.store(0, Ordering::SeqCst);
    value = value.with_plain(2);
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.plain.0, 2);
    ORDER.store(0, Ordering::SeqCst);
    value.set_option(3);
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.option.as_ref().unwrap().0, 3);
    ORDER.store(0, Ordering::SeqCst);
    value = value.with_option(4);
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.option.as_ref().unwrap().0, 4);
    ORDER.store(0, Ordering::SeqCst);
    value.set_inactive_plain(5);
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.inactive_plain.0, 5);
    ORDER.store(0, Ordering::SeqCst);
    value = value.with_inactive_plain(6);
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.inactive_plain.0, 6);
    ORDER.store(0, Ordering::SeqCst);
    value.set_inactive_option(7);
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.inactive_option.as_ref().unwrap().0, 7);
    ORDER.store(0, Ordering::SeqCst);
    value = value.with_inactive_option(8);
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.inactive_option.as_ref().unwrap().0, 8);

    ORDER.store(0, Ordering::SeqCst);
    PANIC_ON_CALL_DROP.store(true, Ordering::SeqCst);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      value.set_plain(9);
    }));
    assert!(result.is_err());
    assert_eq!(ORDER.load(Ordering::SeqCst), 123);
    assert_eq!(value.plain.0, 9);

    macro_rules! check_fallible {
      ($set:ident, $with:ident, $read:expr) => {{
        let read = $read;
        let previous = read(&value);
        ORDER.store(0, Ordering::SeqCst);
        assert_eq!(value.$set(0).err(), Some(MappedError));
        assert_eq!((ORDER.load(Ordering::SeqCst), read(&value)), (13, previous));

        ORDER.store(0, Ordering::SeqCst);
        assert!(value.$set(11).is_ok());
        assert_eq!((ORDER.load(Ordering::SeqCst), read(&value)), (123, 11));
        ORDER.store(0, Ordering::SeqCst);
        value = value.$with(12).unwrap();
        assert_eq!((ORDER.load(Ordering::SeqCst), read(&value)), (123, 12));

        ORDER.store(0, Ordering::SeqCst);
        PANIC_ON_CALL_DROP.store(true, Ordering::SeqCst);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
          let _ = value.$set(13);
        }));
        assert!(result.is_err());
        assert_eq!((ORDER.load(Ordering::SeqCst), read(&value)), (123, 13));
      }};
    }

    check_fallible!(try_set_plain, try_with_plain, |v: &CallableOrder| v.plain.0);
    check_fallible!(try_set_option, try_with_option, |v: &CallableOrder| v
      .option
      .as_ref()
      .unwrap()
      .0);
    check_fallible!(
      try_set_inactive_plain,
      try_with_inactive_plain,
      |v: &CallableOrder| v.inactive_plain.0
    );
    check_fallible!(
      try_set_inactive_option,
      try_with_inactive_option,
      |v: &CallableOrder| v.inactive_option.as_ref().unwrap().0
    );
    drop(value);

    macro_rules! check_with_panic {
      ($with:ident) => {{
        let value = CallableOrder {
          plain: Tracked(0),
          option: Some(Tracked(0)),
          inactive_plain: Tracked(0),
          inactive_option: Some(Tracked(0)),
        };
        ORDER.store(0, Ordering::SeqCst);
        PANIC_ON_CALL_DROP.store(true, Ordering::SeqCst);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
          let _ = value.$with(14);
        }));
        assert!(result.is_err());
        assert_eq!(ORDER.load(Ordering::SeqCst), 1_232_222);
      }};
    }

    check_with_panic!(try_with_plain);
    check_with_panic!(try_with_option);
    check_with_panic!(try_with_inactive_plain);
    check_with_panic!(try_with_inactive_option);
  }

  #[allow(const_item_mutation)]
  mod callable {
    use super::View;
    use core::ops::{Deref, DerefMut};

    struct Callable(fn(u8) -> u8);

    impl Deref for Callable {
      type Target = dyn FnMut(u8) -> u8;

      fn deref(&self) -> &Self::Target {
        &self.0
      }
    }

    impl DerefMut for Callable {
      fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
      }
    }

    const CALL: Callable = Callable(|value| value + 1);

    #[derive(View)]
    #[view(skip(get), view = none)]
    struct Value {
      #[deprecated]
      #[view(setter(type = u8, fn = CALL))]
      value: u8,
    }

    #[test]
    #[allow(deprecated)]
    fn fn_mut_callable_keeps_its_original_call() {
      let mut value = Value { value: 0 };
      value.set_value(3);
      assert_eq!(value.value, 4);
    }
  }
}
