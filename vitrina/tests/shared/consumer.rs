//! An ordinary consumer's required fields, default sources, projections, and enum parsing.

use vitrina::View;

mod sibling_default_bound_context {
  #![deny(deprecated)]

  use super::View;

  #[deprecated]
  trait Legacy {}

  #[allow(deprecated)]
  impl Legacy for u8 {}

  #[allow(deprecated)]
  #[derive(View)]
  #[view(skip(get), view = none, default(fields))]
  struct Config<T> {
    #[view(default(value = None, fn(bound = T: Legacy, attrs(allow(deprecated)))))]
    value: Option<T>,
    #[view(default(value = 7))]
    other: u8,
  }

  #[test]
  fn item_allowance_covers_the_shared_bound() {
    let value = Config::<u8>::default();
    assert!(Config::<u8>::default_value().is_none());
    assert!(value.value.is_none());
    assert_eq!(value.other, 7);
  }
}

#[derive(View)]
#[view]
#[view(new)]
pub struct SharedView {
  #[view]
  #[r#view(get(by = view))]
  value: u8,
  #[cfg_attr(all(), cfg_attr(all(), view))]
  nested: u8,
}

fn shared_view(value: &SharedView) -> View<'_, SharedView> {
  <SharedView as vitrina::Viewable>::view(value)
}

#[derive(View)]
#[view]
#[view(as_str, from_str)]
pub enum SharedMode {
  #[view]
  First,
  #[r#view(str = "second")]
  Second,
}

mod facade {
  pub use vitrina as runtime;
}

#[derive(facade::runtime::View)]
#[view(crate = crate::consumer::facade::runtime, new)]
pub struct Qualified {
  value: u8,
}

#[test]
fn view_import_resolves_the_derive_and_projection_alias() {
  let value = SharedView::new(7, 8);
  let projection: View<'_, SharedView> = shared_view(&value);
  assert_eq!((projection.value(), projection.nested()), (7, 8));
  assert_eq!(SharedMode::First.as_str(), "First");
  assert!("second".parse::<SharedMode>().unwrap().is_second());

  let qualified = Qualified::new(9);
  assert_eq!(qualified.value(), 9);
}

#[test]
fn raw_view_words_work_in_the_derive() {
  #[derive(View)]
  #[r#view(r#view = r#none)]
  struct Raw {
    #[r#view(r#get(r#by = r#view))]
    value: u8,
  }

  assert_eq!(Raw { value: 7 }.value(), 7);
}

mod foreign_attributes_in_expressions {
  #![deny(warnings)]

  use super::View;

  #[derive(View)]
  #[view(default(fields), view = none)]
  struct Defaulted {
    #[view(default(value = { #[cfg_attr(any(), units("7"ms, __vitrina_tag))] let n = 6; n + 1 }))]
    value: u8,
  }

  #[derive(View)]
  #[view(new, view = none)]
  struct Initialised {
    #[view(new(init(value = { #[cfg_attr(any(), units("7"ms, __vitrina_tag))] let n = 6; n + 1 })))]
    value: u8,
  }

  #[test]
  fn foreign_payloads_do_not_affect_defaults_or_initializers() {
    assert_eq!(Defaulted::default().value(), 7);
    assert_eq!(Initialised::new().value(), 7);
  }
}

mod higher_ranked_try_into_error {
  #![deny(unused_parens)]

  use super::View;

  struct Input(Option<u8>);
  type Rejection = for<'a> fn(&'a str) -> &'a str;

  fn reject(message: &str) -> &str {
    message
  }

  impl TryFrom<Input> for u8 {
    type Error = Rejection;

    fn try_from(input: Input) -> Result<Self, Self::Error> {
      input.0.ok_or(reject as Rejection)
    }
  }

  #[derive(View)]
  #[view(view = none)]
  struct Packet {
    #[view(
      setter(try_into, error = for<'a> fn(&'a str) -> &'a str),
      with(try_into, error = for<'a> fn(&'a str) -> &'a str),
    )]
    value: u8,
  }

  #[test]
  fn setters_accept_higher_ranked_function_pointer_errors() {
    let message = String::from("rejected");
    let mut packet = Packet { value: 0 };
    assert!(packet.set_value(Input(Some(7))).is_ok());
    assert_eq!(packet.value(), 7);
    let error = packet.set_value(Input(None)).err().unwrap();
    assert_eq!(error(&message), message.as_str());
    assert_eq!(packet.value(), 7);

    let packet = packet.with_value(Input(Some(9))).unwrap();
    assert_eq!(packet.value(), 9);
    let error = packet.with_value(Input(None)).err().unwrap();
    assert_eq!(error(&message), message.as_str());
  }
}

mod mutable_setter_error_lifetimes {
  use super::View;

  mod owned {
    use super::View;

    type ErrAlias = core::num::TryFromIntError;

    macro_rules! owned_error {
      () => {
        core::num::TryFromIntError
      };
    }

    #[derive(View)]
    #[view(skip(get), view = none)]
    struct Packet {
      #[view(setter(try_into, error = ErrAlias))]
      alias: u8,
      #[view(setter(try_into, error = owned_error!()))]
      opaque: u8,
    }

    #[test]
    fn saved_setters_borrow_independently_with_owned_errors() {
      let mut packet = Packet {
        alias: 0,
        opaque: 0,
      };
      let set = Packet::set_alias::<u16>;
      assert!(set(&mut packet, 1).is_ok());
      assert!(set(&mut packet, 2).is_ok());
      assert!(set(&mut packet, 256).is_err());
      assert_eq!(packet.alias, 2);

      let set: fn(&mut Packet, u16) -> Result<&mut Packet, ErrAlias> = Packet::set_alias::<u16>;
      assert!(set(&mut packet, 3).is_ok());
      assert!(set(&mut packet, 4).is_ok());
      assert_eq!(packet.alias, 4);

      let set = Packet::set_opaque::<u16>;
      assert!(set(&mut packet, 5).is_ok());
      assert!(set(&mut packet, 6).is_ok());
      assert!(set(&mut packet, 256).is_err());
      let set: fn(&mut Packet, u16) -> Result<&mut Packet, ErrAlias> = Packet::set_opaque::<u16>;
      assert!(set(&mut packet, 7).is_ok());
      assert_eq!(packet.opaque, 7);
    }
  }

  #[derive(Debug, PartialEq, Eq)]
  struct Borrowed<'a>(&'a str);

  type ErrAlias<'a> = Borrowed<'a>;

  impl<'a, 's: 'a> From<&'s str> for Borrowed<'a> {
    fn from(message: &'s str) -> Self {
      Self(message)
    }
  }

  enum Input<'a> {
    Value(u8),
    Reject(&'a str),
  }

  impl<'a> TryFrom<Input<'a>> for u8 {
    type Error = &'a str;

    fn try_from(input: Input<'a>) -> Result<Self, Self::Error> {
      match input {
        Input::Value(value) => Ok(value),
        Input::Reject(message) => Err(message),
      }
    }
  }

  #[derive(View)]
  #[view(skip(get), view = none)]
  struct BorrowedState {
    #[view(setter(try_into, error = ErrAlias, attrs(allow(elided_lifetimes_in_paths))))]
    inferred: u8,
    #[view(setter(try_into, error = ErrAlias<'_>))]
    explicit: u8,
  }

  #[test]
  fn inferred_and_explicit_borrowed_errors_use_a_local_message() {
    let message = String::from("invalid port");
    let mut state = BorrowedState {
      inferred: 0,
      explicit: 0,
    };
    assert!(state.set_inferred(Input::Value(7)).is_ok());
    let error = state.set_inferred(Input::Reject(&message)).err();
    assert!(state.set_inferred(Input::Value(8)).is_ok());
    assert_eq!(error, Some(Borrowed(&message)));
    assert_eq!(state.inferred, 8);

    assert!(state.set_explicit(Input::Value(9)).is_ok());
    assert_eq!(
      state.set_explicit(Input::Reject(&message)).err(),
      Some(Borrowed(&message))
    );
    assert_eq!(state.explicit, 9);
  }
}

mod borrowed_projection_error {
  use super::View;

  trait Errors<'a> {
    type Message: ?Sized;
  }

  impl<'a, 's> Errors<'a> for State<'s>
  where
    's: 'a,
  {
    type Message = str;
  }

  #[derive(View)]
  #[view(skip(get), view = none)]
  struct State<'s> {
    tag: &'s str,
    #[view(setter(try_into, error = &<Self as Errors<'_>>::Message))]
    port: u8,
  }

  enum Input<'a> {
    Port(u8),
    Reject(&'a str),
  }

  impl<'a> TryFrom<Input<'a>> for u8 {
    type Error = &'a str;

    fn try_from(input: Input<'a>) -> Result<Self, Self::Error> {
      match input {
        Input::Port(value) => Ok(value),
        Input::Reject(error) => Err(error),
      }
    }
  }

  #[test]
  fn setter_projects_an_error_from_a_nonstatic_receiver() {
    let tag = String::from("borrowed");
    let message = String::from("bad port");
    let mut state = State { tag: &tag, port: 0 };
    assert!(state.set_port(Input::Port(7)).is_ok());
    assert_eq!((state.tag, state.port), ("borrowed", 7));
    assert_eq!(
      state.set_port(Input::Reject(&message)).err(),
      Some(message.as_str())
    );
    assert_eq!(state.port, 7);
  }
}

mod higher_ranked_callback_fields {
  #![deny(unused_parens)]

  use super::View;

  #[derive(View)]
  #[view(view = none, new, clear, take, default(fields))]
  struct Slot<T> {
    callback: for<'a> fn(&'a T) -> &'a T,
  }

  fn identity<T>(value: &T) -> &T {
    value
  }

  #[test]
  fn callback_field_keeps_its_higher_ranked_type() {
    let slot = Slot::new(identity::<u32>);
    let value = 7;
    assert_eq!((slot.callback)(&value), &7);
  }
}

mod viewable_higher_ranked_bounds {
  use vitrina::{ConstViewable, ConstViewableMut, Viewable, ViewableMut};

  trait PairMarker<A, B> {}

  impl<'a> PairMarker<&'a u8, &'a u8> for [u8; 2] {}

  const fn keep<T: ?Sized>(value: &T) -> &T {
    value
  }

  const fn keep_mut<T: ?Sized>(value: &mut T) -> &mut T {
    value
  }

  struct RuntimeBag<T>(T);
  struct ConstMutBag<T>(T);
  struct ConstBag<T>(T);

  vitrina::viewable! {
    runtime impl [T: for<'a> PairMarker<&'a u8, &'a u8>] RuntimeBag<T>
    where [for<'a> &'a T: IntoIterator<Item = &'a u8>] {
      view<'x>(v) -> &'x T { let result: &'x T = &v.0; keep(result) }
      view_ref<'x>(v) -> &'x RuntimeBag<T> { let result: &'x RuntimeBag<T> = v; keep(result) }
      view_mut<'x>(v) -> &'x mut T { let result: &'x mut T = &mut v.0; keep_mut(result) }
      view_ref_mut<'x>(v) -> &'x mut RuntimeBag<T> {
        let result: &'x mut RuntimeBag<T> = v;
        keep_mut(result)
      }
    }
  }

  vitrina::viewable! {
    const_mut impl [T: for<'a> PairMarker<&'a u8, &'a u8>] ConstMutBag<T>
    where [for<'a> &'a T: IntoIterator<Item = &'a u8>] {
      view<'x>(v) -> &'x T { let result: &'x T = &v.0; keep(result) }
      view_ref<'x>(v) -> &'x ConstMutBag<T> { let result: &'x ConstMutBag<T> = v; keep(result) }
      view_mut<'x>(v) -> &'x mut T { let result: &'x mut T = &mut v.0; keep_mut(result) }
      view_ref_mut<'x>(v) -> &'x mut ConstMutBag<T> {
        let result: &'x mut ConstMutBag<T> = v;
        keep_mut(result)
      }
    }
  }

  vitrina::viewable! {
    impl [T: for<'a> PairMarker<&'a u8, &'a u8>] ConstBag<T>
    where [for<'a> &'a T: IntoIterator<Item = &'a u8>] {
      view<'x>(v) -> &'x T { let result: &'x T = &v.0; keep(result) }
      view_ref<'x>(v) -> &'x ConstBag<T> { let result: &'x ConstBag<T> = v; keep(result) }
      view_mut<'x>(v) -> &'x mut T { let result: &'x mut T = &mut v.0; keep_mut(result) }
      view_ref_mut<'x>(v) -> &'x mut ConstBag<T> {
        let result: &'x mut ConstBag<T> = v;
        keep_mut(result)
      }
    }
  }

  struct NamedLifetime(u8);

  vitrina::viewable! {
    runtime impl [] NamedLifetime {
      view<'a>(v) -> &'a u8 { let result: &'a u8 = &v.0; keep(result) }
      view_ref<'a>(v) -> &'a NamedLifetime { v }
      view_mut<'a>(v) -> &'a mut u8 { &mut v.0 }
      view_ref_mut<'a>(v) -> &'a mut NamedLifetime { v }
    }
  }

  macro_rules! owned_bag {
    ($name:ident, [$($mode:tt)*]) => {
      struct $name<T>(T);

      vitrina::viewable! {
        $($mode)* impl [T: for<'a> PairMarker<&'a u8, &'a u8>] $name<T>
        where [for<'a> &'a T: IntoIterator<Item = &'a u8>] {
          view(_v) -> u8 { 9 }
          view_ref<'x>(v) -> &'x Self { v }
          view_mut<'x>(v) -> &'x mut T { &mut v.0 }
          view_ref_mut<'x>(v) -> &'x mut Self { v }
        }
      }
    };
  }

  owned_bag!(OwnedRuntime, [runtime]);
  owned_bag!(OwnedConstMut, [const_mut]);
  owned_bag!(OwnedConst, []);

  macro_rules! borrowed_label {
    ($name:ident, [$($mode:tt)*]) => {
      struct $name<'a>(&'a str);

      vitrina::viewable! {
        $($mode)* impl ['a] $name<'a> {
          view(label) -> &'a str { label.0 }
          view_ref<'x>(label) -> &'x Self { label }
          view_mut<'x>(label) -> &'x mut &'a str { &mut label.0 }
          view_ref_mut<'x>(label) -> &'x mut Self { label }
        }
      }
    };
  }

  borrowed_label!(RuntimeLabel, [runtime]);
  borrowed_label!(ConstMutLabel, [const_mut]);
  borrowed_label!(ConstLabel, []);

  type Full = ConstBag<[u8; 2]>;
  type Mutable = ConstMutBag<[u8; 2]>;
  type OwnedFull = OwnedConst<[u8; 2]>;

  const CONST_VIEW: u8 = {
    let bag = ConstBag([1, 2]);
    let view = <<Full as ConstViewable>::Viewer>::view(&<Full as ConstViewable>::VIEWER, &bag);
    view[0]
  };

  const CONST_OPTION_VIEW: u8 = {
    let bag = Some(ConstBag([3, 4]));
    match <<Option<Full> as ConstViewable>::Viewer>::view(
      &<Option<Full> as ConstViewable>::VIEWER,
      &bag,
    ) {
      Some(view) => view[1],
      None => 0,
    }
  };

  const CONST_OWNED_OPTION: Option<u8> = {
    let bag = Some(OwnedConst([3, 4]));
    <<Option<OwnedFull> as ConstViewable>::Viewer>::view(
      &<Option<OwnedFull> as ConstViewable>::VIEWER,
      &bag,
    )
  };

  const CONST_OPTION_MUT: u8 = {
    let mut bag = Some(ConstMutBag([5, 6]));
    if let Some(view) = <<Option<Mutable> as ConstViewableMut>::ViewerMut>::view_mut(
      &<Option<Mutable> as ConstViewableMut>::VIEWER_MUT,
      &mut bag,
    ) {
      view[0] = 7;
    }
    match bag {
      Some(bag) => bag.0[0],
      None => 0,
    }
  };

  macro_rules! check_roles {
    ($bag:expr) => {{
      let mut bag = $bag;
      assert_eq!(Viewable::view(&bag), &[1, 2]);
      assert_eq!(Viewable::view_ref(&bag).0, [1, 2]);
      ViewableMut::view_mut(&mut bag)[0] = 3;
      ViewableMut::view_ref_mut(&mut bag).0[1] = 4;
      assert_eq!(bag.0, [3, 4]);
    }};
  }

  #[test]
  fn explicit_projection_lifetimes_do_not_capture_higher_ranked_bounds() {
    check_roles!(RuntimeBag([1, 2]));
    check_roles!(ConstMutBag([1, 2]));
    check_roles!(ConstBag([1, 2]));
    assert_eq!(Viewable::view(&NamedLifetime(8)), &8);
    assert_eq!(Viewable::view(&OwnedRuntime([1, 2])), 9);
    assert_eq!(Viewable::view(&OwnedConstMut([1, 2])), 9);
    assert_eq!(Viewable::view(&OwnedConst([1, 2])), 9);

    let text = String::from("stored");
    let runtime = {
      let label = RuntimeLabel(&text);
      Viewable::view(&label)
    };
    let const_mut = {
      let label = ConstMutLabel(&text);
      Viewable::view(&label)
    };
    let const_view = {
      let label = ConstLabel(&text);
      Viewable::view(&label)
    };
    assert_eq!(
      (runtime, const_mut, const_view),
      ("stored", "stored", "stored")
    );
    assert_eq!((CONST_VIEW, CONST_OPTION_VIEW, CONST_OPTION_MUT), (1, 4, 7));
    assert_eq!(CONST_OWNED_OPTION, Some(9));
  }
}

mod viewable_projection_binding_scope {
  macro_rules! case {
    ($module:ident, [$($mode:tt)*], $binding:ident, { $($read:tt)* }, { $($extra:tt)* }) => {
      mod $module {
        #![deny(warnings)]

        use vitrina::{Viewable, ViewableMut};

        const fn width() -> usize {
          4
        }

        struct Bits<const N: usize>([u8; N]);

        vitrina::viewable! {
          $($mode)* impl [] Bits<{ $binding() }> {
            view<'a>($binding) -> Option<u8> { $($read)* }
            view_ref<'b>($binding) -> &'b Self {
              #![allow(unused_parens)]
              ($binding)
            }
            view_mut<'c>($binding) -> &'c mut u8 { &mut $binding.0[0] }
            view_ref_mut<'d>($binding) -> &'d mut Self { $binding }
          }
        }

        $($extra)*

        #[test]
        fn all_roles_use_the_local_projection_binding() {
          let mut value = Bits([1, 2, 3, 4]);
          assert_eq!(Viewable::view(&value), Some(1));
          assert_eq!(Viewable::view_ref(&value).0, [1, 2, 3, 4]);
          *ViewableMut::view_mut(&mut value) = 7;
          ViewableMut::view_ref_mut(&mut value).0[1] = 8;
          assert_eq!(value.0, [7, 8, 3, 4]);
        }
      }
    };
  }

  case!(
    runtime,
    [runtime],
    width,
    {
      #![track_caller]
      #![allow(clippy::needless_return)]
      let index = if width.0[0] == 0 { 4 } else { 0 };
      return Some(*width.0.get(index)?);
    },
    {
      #[test]
      fn question_mark_returns_from_the_projection() {
        assert_eq!(Viewable::view(&Bits([0, 2, 3, 4])), None);
      }
    }
  );

  case!(const_mut, [const_mut], width, { Some(width.0[0]) }, {
    use vitrina::{ConstOptionViewableMut, ConstViewableMut};

    type B = Bits<{ width() }>;
    const MUTATED: u8 = {
      let mut value = Bits([1, 2, 3, 4]);
      *<<B as ConstViewableMut>::ViewerMut>::view_mut(
        &<B as ConstViewableMut>::VIEWER_MUT,
        &mut value,
      ) = 9;
      value.0[0]
    };
    const OPTIONAL: u8 = {
      let mut value = Some(Bits([1, 2, 3, 4]));
      if let Some(view) = <<B as ConstOptionViewableMut>::OptionViewerMut>::view_mut(
        &<B as ConstOptionViewableMut>::OPTION_VIEWER_MUT,
        &mut value,
      ) {
        *view = 8;
      }
      match value {
        Some(value) => value.0[0],
        None => 0,
      }
    };

    #[test]
    fn mutable_const_viewers_use_the_same_projection() {
      assert_eq!((MUTATED, OPTIONAL), (9, 8));
    }
  });

  case!(full, [], width, { Some(width.0[0]) }, {
    use vitrina::{ConstOptionViewable, ConstViewable, ConstViewableMut};

    type B = Bits<{ width() }>;
    const READ: Option<u8> = {
      let value = Bits([1, 2, 3, 4]);
      <<B as ConstViewable>::Viewer>::view(&<B as ConstViewable>::VIEWER, &value)
    };
    const OPTIONAL: Option<Option<u8>> = {
      let value = Some(Bits([1, 2, 3, 4]));
      <<B as ConstOptionViewable>::OptionViewer>::view(
        &<B as ConstOptionViewable>::OPTION_VIEWER,
        &value,
      )
    };
    const MUTATED: u8 = {
      let mut value = Bits([1, 2, 3, 4]);
      *<<B as ConstViewableMut>::ViewerMut>::view_mut(
        &<B as ConstViewableMut>::VIEWER_MUT,
        &mut value,
      ) = 6;
      value.0[0]
    };

    #[test]
    fn const_viewers_use_the_same_projection() {
      assert_eq!((READ, OPTIONAL, MUTATED), (Some(1), Some(Some(1)), 6));
    }
  });
}

fn tag_slice(tags: &Option<Vec<u8>>) -> Option<&[u8]> {
  tags.as_deref()
}

#[derive(View)]
#[view(new)]
pub struct Options {
  endpoint: String,
  #[view(default(value = 3, fn, const))]
  retries: u16,
  #[view(new(arg), default(value = None), get(type = Option<&[u8]>, fn = tag_slice))]
  tags: Option<Vec<u8>>,
}

#[derive(Debug, PartialEq, Eq, View)]
#[view(as_str, from_str)]
pub enum Mode {
  Fast,
  Slow,
}

#[test]
fn defaults_and_explicit_nullable_projection_work() {
  let none = Options::new(String::from("service"), None);
  assert_eq!(none.endpoint(), "service");
  assert_eq!(none.retries(), 3);
  assert_eq!(none.tags(), None);
  assert_eq!(Options::default_retries(), 3);
  assert_eq!(Options::DEFAULT_RETRIES, 3);

  let some = Options::new(String::from("other"), Some(vec![1, 2]));
  assert_eq!(some.tags(), Some(&[1, 2][..]));
}

#[test]
fn enum_strings_parse_and_reject_unknown_values() {
  assert_eq!(Mode::Fast.as_str(), "Fast");
  assert_eq!("Slow".parse::<Mode>().ok(), Some(Mode::Slow));
  assert!("other".parse::<Mode>().is_err());
}

const FIRST_TAG: u8 = 7;

macro_rules! tag {
  ($($ignored:tt)*) => {
    9
  };
}

#[repr(u8)]
#[derive(View)]
#[view(view = none)]
pub enum Tagged {
  First = FIRST_TAG,
  Second = tag!(__vitrina_hidden),
}

#[test]
fn enum_discriminants_keep_const_and_macro_values() {
  let first = Tagged::First;
  assert!(first.is_first());
  assert_eq!(first as u8, 7);
  let second = Tagged::Second;
  assert!(second.is_second());
  assert_eq!(second as u8, 9);
}

mod local_macro_rules_defaults {
  #![deny(warnings)]

  use super::View;

  #[derive(View)]
  #[view(default(fields), view = none)]
  struct Delay {
    #[view(default(value = {
      macro_rules! r#type {
        ("7"ms, __vitrina_hidden) => { 7u8 };
      }
      r#type!("7"ms, __vitrina_hidden)
    }))]
    n: u8,
  }

  #[test]
  fn local_matchers_are_opaque_to_validation() {
    assert_eq!(Delay::default().n(), 7);
  }
}

mod raw_gen_defaults {
  use super::View;

  macro_rules! r#gen {
    ($ignored:tt) => {
      7u8
    };
  }

  #[derive(View)]
  #[view(default(fields), view = none)]
  struct Defaults {
    #[view(default(value = r#gen!("7"ms)))]
    suffix: u8,
    #[view(default(value = r#gen!(__vitrina_x)))]
    reserved: u8,
  }

  #[test]
  fn raw_gen_macro_arguments_are_opaque() {
    let value = Defaults::default();
    assert_eq!((value.suffix(), value.reserved()), (7, 7));
  }
}

macro_rules! exercise_payload_projections {
  ($name:ident) => {{
    let mut value = $name::Code(10);
    assert!(value.is_code());
    assert_eq!(value.unwrap_code_ref(), &10);
    *value.unwrap_code_mut() = 11;
    assert_eq!(value.unwrap_code(), 11);

    let mut value = $name::Code(12);
    assert_eq!(value.try_unwrap_code_ref().ok(), Some(&12));
    *value.try_unwrap_code_mut().ok().unwrap() = 13;
    assert_eq!(value.try_unwrap_code().ok(), Some(13));
    assert!($name::Pending.try_unwrap_code().is_err());
  }};
}

mod deprecated_payload {
  #![deny(deprecated)]

  use super::View;

  #[derive(View)]
  #[view(view = none)]
  enum DirectPayload {
    #[view(unwrap, try_unwrap)]
    Code(#[deprecated] u16),
    Pending,
  }

  #[derive(View)]
  #[view(view = none)]
  enum ConditionalPayload {
    #[view(unwrap, try_unwrap)]
    Code(#[cfg_attr(test, deprecated)] u16),
    Pending,
  }

  #[derive(View)]
  #[view(view = none)]
  enum CombinedPayload {
    #[deprecated]
    #[view(unwrap, try_unwrap)]
    Code(#[deprecated] u16),
    Pending,
  }

  #[test]
  fn deprecated_payload_projections_are_usable() {
    exercise_payload_projections!(DirectPayload);
    exercise_payload_projections!(ConditionalPayload);
  }

  #[test]
  #[allow(deprecated)]
  fn variant_and_payload_deprecation_guards_compose() {
    exercise_payload_projections!(CombinedPayload);
  }
}

#[forbid(deprecated)]
mod inactive_payload {
  use super::View;

  #[derive(View)]
  #[view(view = none)]
  enum Status {
    #[view(unwrap, try_unwrap)]
    Code(#[cfg_attr(not(test), deprecated)] u16),
    Pending,
  }

  #[test]
  fn inactive_deprecation_does_not_conflict_with_forbid() {
    exercise_payload_projections!(Status);
  }
}

mod replace_family {
  use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
  };

  use super::View;

  #[derive(Debug, PartialEq, Eq)]
  struct NoDefault(u32);

  struct DropCounter {
    id: u32,
    drops: Rc<Cell<usize>>,
  }

  impl DropCounter {
    fn new(id: u32, drops: &Rc<Cell<usize>>) -> Self {
      Self {
        id,
        drops: Rc::clone(drops),
      }
    }
  }

  impl Drop for DropCounter {
    fn drop(&mut self) {
      self.drops.set(self.drops.get() + 1);
    }
  }

  #[derive(View)]
  #[view(view = none)]
  struct Concrete {
    #[view(get(by = ref), replace)]
    non_list: NoDefault,
    #[view(replace(const))]
    const_val: u32,
    #[view(get(by = ref), replace)]
    counted: DropCounter,
    #[view(seq(take = false, replace))]
    items: Vec<u8>,
    #[view(map(take = false, replace))]
    scores: BTreeMap<u8, u8>,
    #[view(set(take = false, replace))]
    flags: BTreeSet<u8>,
    #[view(replace, optional(seq(replace)))]
    tags: Option<Vec<u8>>,
  }

  #[derive(View)]
  #[view(view = none)]
  struct Generic<T> {
    #[view(get(by = ref), replace(const))]
    value: T,
  }

  #[derive(View)]
  #[view(view = none, seq(take = false, replace), map(take = false, replace), set(take = false, replace))]
  struct TypeLevelTables {
    #[view(seq)]
    items: Vec<u8>,
    #[view(map)]
    scores: BTreeMap<u8, u8>,
    #[view(set)]
    flags: BTreeSet<u8>,
    #[view(seq(replace = false))]
    no_replace: Vec<u8>,
  }

  const fn swap_const(c: &mut Generic<u16>, next: u16) -> u16 {
    c.replace_value(next)
  }

  #[test]
  fn replace_works_for_non_default_const_drop_counted_tables_and_option_vec() {
    const REPLACED: (u16, u16) = {
      let mut g = Generic { value: 10 };
      let old = swap_const(&mut g, 20);
      (old, g.value)
    };
    assert_eq!(REPLACED, (10, 20));
    let drops = Rc::new(Cell::new(0));
    let mut c = Concrete {
      non_list: NoDefault(1),
      const_val: 7,
      counted: DropCounter::new(10, &drops),
      items: vec![1, 2],
      scores: BTreeMap::from([(1, 10)]),
      flags: BTreeSet::from([3]),
      tags: Some(vec![9]),
    };

    assert_eq!(c.replace_non_list(NoDefault(2)), NoDefault(1));
    assert_eq!(c.non_list.0, 2);

    assert_eq!(c.replace_const_val(8), 7);
    assert_eq!(c.const_val(), 8);

    // Replacing moves the old value out without dropping it; dropping the returned value drops once.
    let old_counted = c.replace_counted(DropCounter::new(20, &drops));
    assert_eq!(old_counted.id, 10);
    assert_eq!(drops.get(), 0);
    drop(old_counted);
    assert_eq!(drops.get(), 1);
    assert_eq!(c.counted.id, 20);

    // Collection tables (`vec`, `map`, `members`) with `take = false, replace`.
    assert_eq!(c.replace_items(vec![4, 5]), vec![1, 2]);
    assert_eq!(c.items(), &[4, 5]);
    assert_eq!(
      c.replace_scores(BTreeMap::from([(2, 20)])),
      BTreeMap::from([(1, 10)])
    );
    assert_eq!(c.scores().get(&2), Some(&20));
    assert_eq!(c.replace_flags(BTreeSet::from([4])), BTreeSet::from([3]));
    assert!(c.flags().contains(&4));

    // Coexistence of `Family::Replace` (`replace_tags`) and `option_vec(replace)` (`tags_replace`).
    let prev_opt: Option<Vec<u8>> = c.replace_tags(None);
    assert_eq!(prev_opt, Some(vec![9]));
    assert_eq!(c.tags(), None);
    let prev_from_option_vec: Option<Vec<u8>> = c.tags_replace(vec![5, 6]);
    assert_eq!(prev_from_option_vec, None);
    assert_eq!(c.tags(), Some(&[5, 6][..]));
    let prev_opt2: Option<Vec<u8>> = c.replace_tags(Some(vec![7]));
    assert_eq!(prev_opt2, Some(vec![5, 6]));
    assert_eq!(c.tags(), Some(&[7][..]));

    // Generic `!Default` struct.
    let mut g = Generic {
      value: NoDefault(11),
    };
    assert_eq!(g.replace_value(NoDefault(12)), NoDefault(11));
    assert_eq!(g.value(), &NoDefault(12));

    // Drop `c`: only the current `DropCounter` (id 20) drops now, total = 2 (never double-dropped).
    drop(c);
    assert_eq!(drops.get(), 2);

    // Type-level table switches.
    let mut tables = TypeLevelTables {
      items: vec![1],
      scores: BTreeMap::from([(1, 2)]),
      flags: BTreeSet::from([3]),
      no_replace: vec![4],
    };
    assert_eq!(tables.replace_items(vec![9]), vec![1]);
    assert_eq!(
      tables.replace_scores(BTreeMap::new()),
      BTreeMap::from([(1, 2)])
    );
    assert_eq!(tables.replace_flags(BTreeSet::new()), BTreeSet::from([3]));
    assert_eq!(tables.no_replace(), &[4]);
  }
}
