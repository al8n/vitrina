use core::{cell::Cell, marker::PhantomData};

use crate::{
  ConstViewable, ConstViewableMut, Inner, Optional, View, ViewMut, Viewable, ViewableMut,
};

// The path form generated code uses: no method syntax, so a trait in the user's scope cannot take
// the call over.
#[allow(unused_macros)]
macro_rules! cview {
  ($t:ty, $v:expr) => {
    <<$t as $crate::ConstViewable>::Viewer>::view(&<$t as $crate::ConstViewable>::VIEWER, $v)
  };
}

#[allow(unused_macros)]
macro_rules! cview_ref {
  ($t:ty, $v:expr) => {
    <<$t as $crate::ConstViewable>::Viewer>::view_ref(&<$t as $crate::ConstViewable>::VIEWER, $v)
  };
}

#[allow(unused_macros)]
macro_rules! cview_mut {
  ($t:ty, $v:expr) => {
    <<$t as $crate::ConstViewableMut>::ViewerMut>::view_mut(
      &<$t as $crate::ConstViewableMut>::VIEWER_MUT,
      $v,
    )
  };
}

#[allow(unused_macros)]
macro_rules! cview_ref_mut {
  ($t:ty, $v:expr) => {
    <<$t as $crate::ConstViewableMut>::ViewerMut>::view_ref_mut(
      &<$t as $crate::ConstViewableMut>::VIEWER_MUT,
      $v,
    )
  };
}

// The table, as bounds. Each function has an empty body and exists to be instantiated.
fn const_view<T: ConstViewable + ?Sized>() {}
fn const_view_mut<T: ConstViewableMut + ?Sized>() {}
fn runtime_view<T: Viewable + ?Sized>() {}
fn runtime_view_mut<T: ViewableMut + ?Sized>() {}

// Every role has a view in a `const fn`.
macro_rules! const_in_every_role {
  ($($t:ty),+ $(,)?) => {
    $(
      const_view::<$t>();
      const_view_mut::<$t>();
      runtime_view::<$t>();
      runtime_view_mut::<$t>();
    )+
  };
}

// Only the mutable roles have a view in a `const fn`.
#[allow(unused_macros)]
macro_rules! const_in_the_mutable_roles {
  ($($t:ty),+ $(,)?) => {
    $(
      const_view_mut::<$t>();
      runtime_view::<$t>();
      runtime_view_mut::<$t>();
    )+
  };
}

// No role has a view in a `const fn`.
#[allow(unused_macros)]
macro_rules! runtime_only {
  ($($t:ty),+ $(,)?) => {
    $(
      runtime_view::<$t>();
      runtime_view_mut::<$t>();
    )+
  };
}

#[test]
fn the_core_table() {
  const_in_every_role!(
    bool,
    char,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    f32,
    f64,
    (),
    core::num::NonZeroU8,
    core::num::NonZeroI64,
    core::num::NonZeroUsize,
    core::time::Duration,
    core::net::IpAddr,
    core::net::Ipv4Addr,
    core::net::Ipv6Addr,
    core::net::SocketAddr,
    core::net::SocketAddrV4,
    core::net::SocketAddrV6,
    core::cmp::Ordering,
    PhantomData<str>,
    &'static str,
    &'static [u8],
    &'static mut u8,
    (u8,),
    (u8, u8),
    (u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8),
    [u8; 3],
    str,
    [u8],
    Cell<u8>,
    core::cell::RefCell<u8>,
    core::cell::OnceCell<u8>,
    Option<u8>,
    Option<&'static str>,
    Option<(u8, u8)>,
    Option<[u8; 2]>,
    Option<PhantomData<u8>>,
  );
}

#[cfg(target_has_atomic = "8")]
#[test]
fn the_atomics() {
  const_in_every_role!(core::sync::atomic::AtomicBool, core::sync::atomic::AtomicU8);
}

#[test]
fn an_option_of_a_mutable_reference_has_only_the_runtime_views() {
  runtime_only!(Option<&'static mut u8>);
}

fn is_optional<T: Optional>() {}

#[test]
fn the_inner_type_of_an_option() {
  let inner: Inner<Option<u8>> = 3;
  assert_eq!(inner, 3);
  is_optional::<Option<u8>>();
}

#[test]
fn copy_scalars_by_value() {
  let mut n = 5u64;
  assert_eq!(n.view(), 5);
  assert_eq!(*n.view_ref(), 5);
  *n.view_mut() = 6;
  assert_eq!(n, 6);
  *n.view_ref_mut() += 1;
  assert_eq!(n, 7);
}

#[test]
fn an_option_never_surfaces_as_a_reference_to_an_option() {
  let mut o = Some(3u8);
  let r: Option<&u8> = o.view_ref();
  assert_eq!(r, Some(&3));
  let m: Option<&mut u8> = o.view_ref_mut();
  *m.unwrap() = 4;
  assert_eq!(o.view(), Some(4));
  if let Some(x) = o.view_mut() {
    *x += 1;
  }
  assert_eq!(o, Some(5));
}

#[test]
fn tuples_arrays_and_cells_are_viewed_by_reference() {
  let t = (1u8, 'x');
  assert_eq!(t.view(), &(1, 'x'));
  let mut a = [1u8, 2, 3];
  assert_eq!(a.view(), &[1, 2, 3]);
  a.view_mut()[0] = 9;
  assert_eq!(a, [9, 2, 3]);
  let c = Cell::new(3u8);
  assert_eq!(c.view().get(), 3);
}

#[cfg(target_has_atomic = "8")]
#[test]
fn atomics_are_viewed_by_reference() {
  use core::sync::atomic::{AtomicU8, Ordering};

  let a = AtomicU8::new(1);
  a.view().store(2, Ordering::Relaxed);
  assert_eq!(a.view_ref().load(Ordering::Relaxed), 2);
}

// The const views, evaluated by the compiler.
const SCALAR: u64 = cview!(u64, &41);
const BORROWED: &str = cview!(&'static str, &"k");
const PAIR_BY_REFERENCE: &(u8, u8) = cview!((u8, u8), &(1, 2));
const TWO_BYTES: &[u8; 2] = cview!([u8; 2], &[7, 8]);
const NO_BYTES: Option<&[u8; 2]> = cview!(Option<[u8; 2]>, &None);
const SOME_BYTE: Option<u8> = cview!(Option<u8>, &Some(9));

const _: () = {
  assert!(SCALAR == 41);
  assert!(BORROWED.len() == 1);
  assert!(PAIR_BY_REFERENCE.0 == 1 && PAIR_BY_REFERENCE.1 == 2);
  assert!(TWO_BYTES[1] == 8);
  assert!(NO_BYTES.is_none());
  assert!(SOME_BYTE.is_some());
};

#[test]
fn the_const_views_were_evaluated() {
  assert_eq!(SCALAR, 41);
  assert_eq!(SOME_BYTE, Some(9));
}

#[test]
fn the_const_mutable_views() {
  let mut n = 1u8;
  *cview_mut!(u8, &mut n) += 1;
  *cview_ref_mut!(u8, &mut n) += 1;
  assert_eq!(n, 3);
  let mut a = [1u8, 2];
  let slice: &mut [u8; 2] = cview_mut!([u8; 2], &mut a);
  slice[0] = 5;
  assert_eq!(a, [5, 2]);
  let mut o = Some(1u8);
  if let Some(x) = cview_mut!(Option<u8>, &mut o) {
    *x = 2;
  }
  assert_eq!(cview_ref!(Option<u8>, &o), Some(&2));
}

// `&'b T` views at the field's own lifetime, not at the borrow of the struct that holds it. Each
// of these returns the view out of a function whose holder dies there, so a view that borrowed
// the holder would not compile.
struct Node<'s> {
  name: &'s str,
}

fn through_the_trait(x: &str) -> &str {
  let holder = x;
  <&str as Viewable>::view(&holder)
}

fn name_of<'s>(node: &Node<'s>) -> &'s str {
  <&'s str as Viewable>::view(&node.name)
}

const fn name_in_a_const_fn<'s>(node: &Node<'s>) -> &'s str {
  cview!(&'s str, &node.name)
}

fn name_of_a_dropped_node(source: &str) -> &str {
  let node = Node { name: source };
  name_of(&node)
}

fn const_name_of_a_dropped_node(source: &str) -> &str {
  let node = Node { name: source };
  name_in_a_const_fn(&node)
}

#[test]
fn borrowed_field_keeps_its_lifetime() {
  assert_eq!(through_the_trait("q"), "q");
  let bytes = *b"abc";
  let source = core::str::from_utf8(&bytes).unwrap();
  assert_eq!(name_of_a_dropped_node(source), "abc");
  assert_eq!(const_name_of_a_dropped_node(source), "abc");
}

const fn read_through<'a>(reference: &'a &mut u32) -> &'a u32 {
  cview!(&mut u32, reference)
}

const fn write_through<'a>(reference: &'a mut &mut u32) -> &'a mut u32 {
  cview_mut!(&mut u32, reference)
}

#[test]
fn a_mutable_borrow_is_viewed_as_a_shared_and_as_a_mutable_one() {
  let mut n = 5u32;
  let mut r = &mut n;
  assert_eq!(*<&mut u32 as Viewable>::view(&r), 5);
  *<&mut u32 as ViewableMut>::view_mut(&mut r) += 1;
  assert_eq!(*read_through(&r), 6);
  *write_through(&mut r) = 7;
  assert_eq!(n, 7);
}

// `Option<UserType>` has a const view. `viewable!` writes it for a type of this crate, from the
// same projections as the others; a type with hand-written impls writes `ConstOptionViewable`
// itself, as `tests/user_crate.rs` does from outside.
struct User {
  id: u32,
}

crate::viewable! {
  impl [] User {
    view<'a>(user) -> &'a User { user }
    view_ref<'a>(user) -> &'a User { user }
    view_mut<'a>(user) -> &'a mut User { user }
    view_ref_mut<'a>(user) -> &'a mut User { user }
  }
}

struct Post {
  author: Option<User>,
}

impl Post {
  const fn author(&self) -> View<'_, Option<User>> {
    cview!(Option<User>, &self.author)
  }

  const fn author_mut(&mut self) -> ViewMut<'_, Option<User>> {
    cview_mut!(Option<User>, &mut self.author)
  }
}

#[test]
fn an_option_of_a_user_type_has_a_const_view() {
  let mut post = Post {
    author: Some(User { id: 7 }),
  };
  assert_eq!(post.author().map(|user| user.id), Some(7));
  if let Some(user) = post.author_mut() {
    user.id = 8;
  }
  assert_eq!(post.author().map(|user| user.id), Some(8));
  let anonymous = Post { author: None };
  assert!(anonymous.author().is_none());
  assert_eq!(
    <Option<User> as Viewable>::view(&post.author).map(|user| user.id),
    Some(8)
  );
}

// A const getter on a field whose type mentions a type parameter takes no bound on the field.
struct Slot<'a, T> {
  by_reference: &'a T,
  maybe: Option<&'a T>,
  array: [T; 2],
  tuple: (T, u8),
}

impl<'a, T> Slot<'a, T> {
  const fn by_reference(&self) -> &'a T {
    cview!(&'a T, &self.by_reference)
  }

  const fn maybe(&self) -> Option<&'a T> {
    cview!(Option<&'a T>, &self.maybe)
  }

  const fn array(&self) -> &[T; 2] {
    cview!([T; 2], &self.array)
  }

  const fn array_mut(&mut self) -> &mut [T; 2] {
    cview_mut!([T; 2], &mut self.array)
  }

  const fn tuple(&self) -> &(T, u8) {
    cview!((T, u8), &self.tuple)
  }
}

#[test]
fn const_getters_on_a_generic_struct() {
  let x = 9u8;
  let mut slot = Slot {
    by_reference: &x,
    maybe: Some(&x),
    array: [1u8, 2],
    tuple: (3u8, 4),
  };
  assert_eq!(*slot.by_reference(), 9);
  assert_eq!(slot.maybe(), Some(&9));
  assert_eq!(slot.array(), &[1, 2]);
  assert_eq!(slot.tuple(), &(3, 4));
  slot.array_mut()[0] = 5;
  assert_eq!(slot.array()[0], 5);
}

// `viewable!`, in each mode and with a `where` clause.
struct Wrapper<T> {
  items: [T; 2],
}

crate::viewable! {
  impl [T] Wrapper<T> {
    view<'a>(wrapper) -> &'a [T] { &wrapper.items }
    view_ref<'a>(wrapper) -> &'a Wrapper<T> { wrapper }
    view_mut<'a>(wrapper) -> &'a mut [T] { &mut wrapper.items }
    view_ref_mut<'a>(wrapper) -> &'a mut Wrapper<T> { wrapper }
  }
}

struct Pair<T>(T, T);

crate::viewable! {
  impl [T] Pair<T> where [T: Copy] {
    view(pair) -> (T, T) { (pair.0, pair.1) }
    view_ref<'a>(pair) -> &'a Pair<T> { pair }
    view_mut<'a>(pair) -> &'a mut Pair<T> { pair }
    view_ref_mut<'a>(pair) -> &'a mut Pair<T> { pair }
  }
}

struct Counter(u8);

crate::viewable! {
  const_mut impl [] Counter {
    view(counter) -> u8 { counter.0 }
    view_ref<'a>(counter) -> &'a Counter { counter }
    view_mut<'a>(counter) -> &'a mut u8 { &mut counter.0 }
    view_ref_mut<'a>(counter) -> &'a mut Counter { counter }
  }
}

struct Name(&'static str);

crate::viewable! {
  runtime impl [] Name {
    view<'a>(name) -> &'a str { name.0 }
    view_ref<'a>(name) -> &'a Name { name }
    view_mut<'a>(name) -> &'a mut &'static str { &mut name.0 }
    view_ref_mut<'a>(name) -> &'a mut Name { name }
  }
}

const PAIR: Pair<u8> = Pair(1, 2);
const PAIR_VIEW: (u8, u8) = cview!(Pair<u8>, &PAIR);

const _: () = assert!(PAIR_VIEW.0 == 1 && PAIR_VIEW.1 == 2);

#[test]
fn viewable_writes_the_runtime_and_the_const_impls() {
  let mut wrapper = Wrapper { items: [1u8, 2] };
  assert_eq!(wrapper.view(), &[1, 2]);
  wrapper.view_mut()[1] = 5;
  assert_eq!(cview!(Wrapper<u8>, &wrapper), &[1, 5]);
  let items = cview_mut!(Wrapper<u8>, &mut wrapper);
  items[0] = 9;
  assert_eq!(wrapper.view_ref().items, [9, 5]);
  assert_eq!(wrapper.view_ref_mut().items, [9, 5]);
}

#[test]
fn viewable_takes_a_where_clause() {
  let mut pair = Pair(3u8, 4);
  assert_eq!(pair.view(), (3, 4));
  pair.view_mut().0 = 5;
  assert_eq!(cview!(Pair<u8>, &pair), (5, 4));
  assert_eq!(PAIR_VIEW, (1, 2));
}

#[test]
fn viewable_const_mut_has_a_const_mutable_view_only() {
  let mut counter = Counter(1);
  assert_eq!(counter.view(), 1);
  *cview_mut!(Counter, &mut counter) += 1;
  assert_eq!(counter.view_ref().0, 2);
  const_view_mut::<Counter>();
}

#[test]
fn viewable_runtime_writes_the_runtime_impls() {
  let mut name = Name("a");
  assert_eq!(name.view(), "a");
  *name.view_mut() = "b";
  assert_eq!(name.view_ref().0, "b");
  runtime_view_mut::<Name>();
}

const SOME_PAIR: Option<(u8, u8)> = cview!(Option<Pair<u8>>, &Some(Pair(1, 2)));

const _: () = assert!(SOME_PAIR.is_some());

const fn maybe_wrapper(wrapper: &Option<Wrapper<u8>>) -> View<'_, Option<Wrapper<u8>>> {
  cview!(Option<Wrapper<u8>>, wrapper)
}

#[test]
fn viewable_writes_the_option_views() {
  let mut wrapper = Some(Wrapper { items: [1u8, 2] });
  assert_eq!(maybe_wrapper(&wrapper), Some(&[1, 2][..]));
  assert!(maybe_wrapper(&None).is_none());
  if let Some(items) = cview_mut!(Option<Wrapper<u8>>, &mut wrapper) {
    items[0] = 7;
  }
  assert_eq!(cview!(Option<Wrapper<u8>>, &wrapper), Some(&[7, 2][..]));
  assert_eq!(
    cview_ref!(Option<Wrapper<u8>>, &wrapper).map(|w| w.items),
    Some([7, 2])
  );
  assert_eq!(
    cview_ref_mut!(Option<Wrapper<u8>>, &mut wrapper).map(|w| w.items),
    Some([7, 2])
  );
  // The view expression is applied to the value inside, so a copying view stays a copy.
  assert_eq!(SOME_PAIR, Some((1, 2)));
  // The same view at runtime.
  assert_eq!(wrapper.view(), Some(&[7, 2][..]));
}

#[test]
fn viewable_const_mut_writes_the_mutable_option_view_only() {
  let mut counter = Some(Counter(1));
  if let Some(count) = cview_mut!(Option<Counter>, &mut counter) {
    *count += 1;
  }
  assert_eq!(counter.view(), Some(2));
  const_view_mut::<Option<Counter>>();
  runtime_only!(Option<Name>);
}

// Early `return` inside a projection stays inside the projection function and never turns a
// present `Option` into `None`.
struct MaybeByte(u8);

crate::viewable! {
  impl [] MaybeByte {
    view(value) -> Option<u8> {
      if value.0 == 0 {
        return None;
      }
      Some(value.0)
    }
    view_ref<'a>(value) -> &'a MaybeByte { value }
    view_mut<'a>(value) -> Option<&'a mut u8> {
      if value.0 == 0 {
        return None;
      }
      Some(&mut value.0)
    }
    view_ref_mut<'a>(value) -> &'a mut MaybeByte { value }
  }
}

const PRESENT_ZERO: Option<Option<u8>> = cview!(Option<MaybeByte>, &Some(MaybeByte(0)));
const PRESENT_SEVEN: Option<Option<u8>> = cview!(Option<MaybeByte>, &Some(MaybeByte(7)));

const _: () = {
  assert!(matches!(PRESENT_ZERO, Some(None)));
  assert!(matches!(PRESENT_SEVEN, Some(Some(7))));
};

#[test]
fn viewable_early_return_keeps_present_option() {
  let mut zero = Some(MaybeByte(0));
  assert_eq!(zero.view(), Some(None));
  assert_eq!(PRESENT_ZERO, Some(None));
  assert_eq!(PRESENT_SEVEN, Some(Some(7)));
  assert!(matches!(zero.view_mut(), Some(None)));
  assert!(matches!(
    cview_mut!(Option<MaybeByte>, &mut zero),
    Some(None)
  ));
  let mut seven = Some(MaybeByte(7));
  if let Some(Some(n)) = cview_mut!(Option<MaybeByte>, &mut seven) {
    *n = 9;
  }
  assert_eq!(cview!(Option<MaybeByte>, &seven), Some(Some(9)));
}

// An impl declaring `'a` can name another borrow lifetime `<'x>` without colliding with `'a`.
struct Borrowed<'a>(&'a str);

crate::viewable! {
  impl ['a] Borrowed<'a> {
    view<'x>(b) -> &'a str { b.0 }
    view_ref<'x>(b) -> &'x Borrowed<'a> { b }
    view_mut<'x>(b) -> &'x mut Borrowed<'a> { b }
    view_ref_mut<'x>(b) -> &'x mut Borrowed<'a> { b }
  }
}

const BORROWED_ITEM: Borrowed<'static> = Borrowed("hi");
const BORROWED_VIEW: &str = cview!(Borrowed<'static>, &BORROWED_ITEM);
const BORROWED_OPT: Option<&str> = cview!(Option<Borrowed<'static>>, &Some(BORROWED_ITEM));

const _: () = {
  assert!(BORROWED_VIEW.len() == 2);
  assert!(BORROWED_OPT.is_some());
};

#[test]
fn viewable_custom_borrow_lifetime_avoids_a_collision() {
  let mut b = Borrowed("abc");
  assert_eq!(b.view(), "abc");
  assert_eq!(b.view_ref().0, "abc");
  assert_eq!(cview!(Borrowed<'_>, &b), "abc");
  cview_mut!(Borrowed<'_>, &mut b).0 = "xyz";
  assert_eq!(b.view(), "xyz");
  assert_eq!(BORROWED_VIEW, "hi");
  assert_eq!(BORROWED_OPT, Some("hi"));
}

mod viewable_caller_helpers {
  use crate::{Viewable, ViewableMut};

  struct ByteWrap(u8);

  const fn __view(w: &ByteWrap) -> u8 {
    w.0
  }

  const fn __view_ref(w: &ByteWrap) -> &ByteWrap {
    w
  }

  const fn __view_mut(w: &mut ByteWrap) -> &mut u8 {
    &mut w.0
  }

  const fn __view_ref_mut(w: &mut ByteWrap) -> &mut ByteWrap {
    w
  }

  #[allow(non_upper_case_globals, dead_code)]
  const inner: u8 = 0;

  #[allow(non_upper_case_globals, dead_code)]
  const value: u8 = 0;

  #[allow(non_snake_case, dead_code)]
  const fn __Viewer(v: u8) -> u8 {
    v
  }

  struct __VitrinaProject(u8);

  crate::viewable! {
    runtime impl [] __VitrinaProject {
      view(w) -> u8 { w.0 }
      view_ref<'a>(w) -> &'a __VitrinaProject { w }
      view_mut<'a>(w) -> &'a mut u8 { &mut w.0 }
      view_ref_mut<'a>(w) -> &'a mut __VitrinaProject { w }
    }
  }

  struct __ViewerType(u8);

  crate::viewable! {
    const_mut impl [] __ViewerType {
      view(w) -> u8 { w.0 }
      view_ref<'a>(w) -> &'a __ViewerType { w }
      view_mut<'a>(w) -> &'a mut u8 { &mut w.0 }
      view_ref_mut<'a>(w) -> &'a mut __ViewerType { w }
    }
  }

  crate::viewable! {
    impl [] ByteWrap {
      view(w) -> u8 { __Viewer(__view(w)) }
      view_ref<'a>(w) -> &'a ByteWrap { __view_ref(w) }
      view_mut<'a>(w) -> &'a mut u8 { __view_mut(w) }
      view_ref_mut<'a>(w) -> &'a mut ByteWrap { __view_ref_mut(w) }
    }
  }

  const CONST_VAL: u8 = <<ByteWrap as crate::ConstViewable>::Viewer>::view(
    &<ByteWrap as crate::ConstViewable>::VIEWER,
    &ByteWrap(42),
  );
  const CONST_OPT: Option<u8> = <<Option<ByteWrap> as crate::ConstViewable>::Viewer>::view(
    &<Option<ByteWrap> as crate::ConstViewable>::VIEWER,
    &Some(ByteWrap(7)),
  );

  const _: () = {
    assert!(CONST_VAL == 42);
    assert!(matches!(CONST_OPT, Some(7)));
  };

  #[test]
  fn caller_functions_named_like_helpers_do_not_recurse() {
    let mut w = ByteWrap(11);
    assert_eq!(w.view(), 11);
    assert_eq!(w.view_ref().0, 11);
    *w.view_mut() = 22;
    assert_eq!(w.view_ref_mut().0, 22);
    assert_eq!(CONST_VAL, 42);
    assert_eq!(CONST_OPT, Some(7));

    let mut opt = Some(ByteWrap(3));
    if let Some(m) = <<Option<ByteWrap> as crate::ConstViewableMut>::ViewerMut>::view_mut(
      &<Option<ByteWrap> as crate::ConstViewableMut>::VIEWER_MUT,
      &mut opt,
    ) {
      *m = 9;
    }
    assert_eq!(opt.as_ref().map(|x| x.0), Some(9));

    let mut p = __VitrinaProject(5);
    assert_eq!(p.view(), 5);
    *p.view_mut() = 6;
    assert_eq!(p.view_ref().0, 6);

    let mut cm = __ViewerType(8);
    assert_eq!(cm.view(), 8);
    *cm.view_mut() = 10;
    assert_eq!(cm.view_ref().0, 10);
  }
}

#[no_implicit_prelude]
mod viewable_no_implicit_prelude {
  pub(super) struct ConstOnly(pub(super) u8);

  crate::viewable! {
    impl [] ConstOnly {
      view(w) -> u8 { w.0 }
      view_ref<'a>(w) -> &'a ConstOnly { w }
      view_mut<'a>(w) -> &'a mut u8 { &mut w.0 }
      view_ref_mut<'a>(w) -> &'a mut ConstOnly { w }
    }
  }

  pub(super) struct ConstMutOnly(pub(super) u8);

  crate::viewable! {
    const_mut impl [] ConstMutOnly {
      view(w) -> u8 { w.0 }
      view_ref<'a>(w) -> &'a ConstMutOnly { w }
      view_mut<'a>(w) -> &'a mut u8 { &mut w.0 }
      view_ref_mut<'a>(w) -> &'a mut ConstMutOnly { w }
    }
  }

  pub(super) struct RuntimeOnly(pub(super) u8);

  crate::viewable! {
    runtime impl [] RuntimeOnly {
      view(w) -> u8 { w.0 }
      view_ref<'a>(w) -> &'a RuntimeOnly { w }
      view_mut<'a>(w) -> &'a mut u8 { &mut w.0 }
      view_ref_mut<'a>(w) -> &'a mut RuntimeOnly { w }
    }
  }
}

#[test]
fn viewable_modes_compile_without_implicit_prelude() {
  use viewable_no_implicit_prelude::{ConstMutOnly, ConstOnly, RuntimeOnly};
  let mut c = ConstOnly(1);
  assert_eq!(c.view(), 1);
  *c.view_mut() = 2;
  assert_eq!(c.view_ref().0, 2);

  let mut cm = ConstMutOnly(3);
  assert_eq!(cm.view(), 3);
  *cm.view_mut() = 4;
  assert_eq!(cm.view_ref().0, 4);

  let mut r = RuntimeOnly(5);
  assert_eq!(r.view(), 5);
  *r.view_mut() = 6;
  assert_eq!(r.view_ref().0, 6);
}

// Viewers are `Copy` markers, so generic `const fn`s can copy or borrow `T::VIEWER` without
// tripping const drop checks, and `OptionRefViewer<T: ?Sized>` accepts unsized types.
const fn copy_viewers<T: ConstViewable + ConstViewableMut + ?Sized>() -> (T::Viewer, T::ViewerMut) {
  let v = T::VIEWER;
  let vm = T::VIEWER_MUT;
  let _ = (v, v, vm, vm);
  (v, vm)
}

const UNSIZED_OPT_VIEWER: crate::OptionRefViewer<str> = crate::OptionRefViewer::new();
const UNSIZED_OPT_MUT_VIEWER: crate::OptionRefMutViewer<str> = crate::OptionRefMutViewer::new();

const _: () = {
  let _ = copy_viewers::<u8>();
  let _ = copy_viewers::<str>();
  let _ = copy_viewers::<Wrapper<u8>>();
  let _ = (UNSIZED_OPT_VIEWER, UNSIZED_OPT_MUT_VIEWER);
};

#[cfg(any(feature = "std", feature = "alloc"))]
mod heap {
  use std::{
    borrow::Cow,
    boxed::Box,
    collections::{BTreeMap, BTreeSet, BinaryHeap, LinkedList, VecDeque},
    ffi::CString,
    rc::Rc,
    string::String,
    vec::Vec,
  };

  use super::{const_view, const_view_mut, runtime_view, runtime_view_mut};
  use crate::{View, ViewMut, Viewable, ViewableMut};

  #[test]
  fn the_heap_table() {
    const_in_every_role!(
      String,
      Vec<u8>,
      Box<str>,
      Box<[u8]>,
      Box<u8>,
      Option<String>,
      Option<Vec<u8>>,
      Option<Box<str>>,
      Option<Box<u8>>,
      BTreeMap<u8, u8>,
      BTreeSet<u8>,
      VecDeque<u8>,
      LinkedList<u8>,
      BinaryHeap<u8>,
    );
    const_in_the_mutable_roles!(
      Rc<u8>,
      Rc<str>,
      Cow<'static, str>,
      CString,
      Option<Rc<u8>>,
      Option<Cow<'static, str>>,
    );
  }

  #[cfg(target_has_atomic = "ptr")]
  #[test]
  fn arc_has_a_const_mutable_view_only() {
    const_in_the_mutable_roles!(std::sync::Arc<u8>, std::sync::Arc<str>);
  }

  #[test]
  fn string_views() {
    let mut s = String::from("ab");
    assert_eq!(s.view(), "ab");
    assert_eq!(s.view_ref().len(), 2);
    s.view_mut().make_ascii_uppercase();
    assert_eq!(s, "AB");
    s.view_ref_mut().push('c');
    assert_eq!(s, "ABc");
  }

  #[test]
  fn vec_views() {
    let mut v = std::vec![1u8, 2];
    assert_eq!(v.view(), &[1, 2][..]);
    v.view_mut()[0] = 9;
    assert!(v.view_ref().capacity() >= 2);
    v.view_ref_mut().push(3);
    assert_eq!(v, [9, 2, 3]);
  }

  #[test]
  fn box_views() {
    let mut b: Box<[u8]> = std::vec![1, 2, 3].into_boxed_slice();
    assert_eq!(b.view(), &[1, 2, 3]);
    b.view_mut()[0] = 4;
    assert_eq!(b.view_ref().len(), 3);
    assert_eq!(*b, [4, 2, 3]);
    let s: Box<str> = "hi".into();
    assert_eq!(s.view(), "hi");
  }

  #[test]
  fn option_never_surfaces_as_a_reference_to_option() {
    let mut o = Some(String::from("x"));
    let r: Option<&String> = o.view_ref();
    assert!(r.is_some());
    let m: Option<&mut String> = o.view_ref_mut();
    m.unwrap().push('y');
    assert_eq!(o.view(), Some("xy"));
    if let Some(s) = o.view_mut() {
      s.make_ascii_uppercase();
    }
    assert_eq!(o.as_deref(), Some("XY"));
  }

  #[test]
  fn rc_views_through_deref_and_is_mutable_as_the_pointer() {
    let mut rc = Rc::new(5u8);
    assert_eq!(*rc.view(), 5);
    assert_eq!(**rc.view_ref(), 5);
    *Rc::make_mut(rc.view_mut()) = 6;
    assert_eq!(*rc, 6);
  }

  #[test]
  fn cow_views_through_deref_and_is_mutable_as_the_cow() {
    let mut cow: Cow<'_, str> = Cow::Borrowed("x");
    assert_eq!(cow.view(), "x");
    cow.view_mut().to_mut().push('y');
    assert_eq!(cow, "xy");
  }

  #[test]
  fn cstring_views_as_a_cstr() {
    let mut c = CString::new("hi").unwrap();
    assert_eq!(c.view().to_bytes(), b"hi");
    let same: &mut CString = c.view_mut();
    assert_eq!(same.as_bytes(), b"hi");
  }

  #[test]
  fn collections_are_viewed_by_reference() {
    let mut map = BTreeMap::<u8, u8>::new();
    map.insert(1, 2);
    assert_eq!(map.view().len(), 1);
    map.view_mut().insert(3, 4);
    assert_eq!(map.view_ref().len(), 2);
    let mut deque = VecDeque::<u8>::new();
    deque.view_mut().push_back(1);
    assert_eq!(deque.view().len(), 1);
  }

  // A view that borrowed the struct holding the field, and not the field, would not compile.
  struct Source {
    text: String,
  }

  struct Lent<'s> {
    text: &'s str,
  }

  fn lend(source: &Source) -> Lent<'_> {
    Lent { text: &source.text }
  }

  fn text_of_a_dropped_holder(source: &Source) -> &str {
    let lent = lend(source);
    <&str as Viewable>::view(&lent.text)
  }

  #[test]
  fn a_borrowed_view_outlives_the_borrow_of_its_holder() {
    let source = Source {
      text: String::from("abc"),
    };
    assert_eq!(text_of_a_dropped_holder(&source), "abc");
  }

  struct Doc {
    title: String,
    tags: Vec<u8>,
    body: Box<[u8]>,
    note: Option<String>,
    labels: Option<Vec<u8>>,
    extra: Option<Box<str>>,
  }

  impl Doc {
    const fn title(&self) -> View<'_, String> {
      cview!(String, &self.title)
    }

    const fn tags(&self) -> View<'_, Vec<u8>> {
      cview!(Vec<u8>, &self.tags)
    }

    const fn body(&self) -> View<'_, Box<[u8]>> {
      cview!(Box<[u8]>, &self.body)
    }

    const fn note(&self) -> View<'_, Option<String>> {
      cview!(Option<String>, &self.note)
    }

    const fn labels(&self) -> View<'_, Option<Vec<u8>>> {
      cview!(Option<Vec<u8>>, &self.labels)
    }

    const fn extra(&self) -> View<'_, Option<Box<str>>> {
      cview!(Option<Box<str>>, &self.extra)
    }

    const fn title_mut(&mut self) -> ViewMut<'_, String> {
      cview_mut!(String, &mut self.title)
    }

    const fn tags_mut(&mut self) -> ViewMut<'_, Vec<u8>> {
      cview_mut!(Vec<u8>, &mut self.tags)
    }

    const fn body_mut(&mut self) -> ViewMut<'_, Box<[u8]>> {
      cview_mut!(Box<[u8]>, &mut self.body)
    }

    const fn note_mut(&mut self) -> ViewMut<'_, Option<String>> {
      cview_mut!(Option<String>, &mut self.note)
    }

    const fn labels_mut(&mut self) -> ViewMut<'_, Option<Vec<u8>>> {
      cview_mut!(Option<Vec<u8>>, &mut self.labels)
    }

    const fn extra_mut(&mut self) -> ViewMut<'_, Option<Box<str>>> {
      cview_mut!(Option<Box<str>>, &mut self.extra)
    }

    const fn tags_ref(&self) -> &Vec<u8> {
      cview_ref!(Vec<u8>, &self.tags)
    }

    const fn note_ref(&self) -> Option<&String> {
      cview_ref!(Option<String>, &self.note)
    }
  }

  fn doc() -> Doc {
    Doc {
      title: String::from("t"),
      tags: std::vec![1],
      body: std::vec![2, 3].into_boxed_slice(),
      note: Some(String::from("n")),
      labels: Some(std::vec![4]),
      extra: Some("e".into()),
    }
  }

  #[test]
  fn const_getters_on_heap_fields() {
    let doc = doc();
    assert_eq!(doc.title(), "t");
    assert_eq!(doc.tags(), &[1u8][..]);
    assert_eq!(doc.body(), &[2u8, 3][..]);
    assert_eq!(doc.note(), Some("n"));
    assert_eq!(doc.labels(), Some(&[4u8][..]));
    assert_eq!(doc.extra(), Some("e"));
    assert_eq!(doc.tags_ref().len(), 1);
    assert_eq!(doc.note_ref().map(String::len), Some(1));
  }

  #[test]
  fn const_mutable_getters_on_heap_fields() {
    let mut doc = doc();
    doc.title_mut().make_ascii_uppercase();
    doc.tags_mut()[0] = 5;
    doc.body_mut()[1] = 6;
    if let Some(note) = doc.note_mut() {
      note.make_ascii_uppercase();
    }
    if let Some(labels) = doc.labels_mut() {
      labels[0] = 7;
    }
    if let Some(extra) = doc.extra_mut() {
      extra.make_ascii_uppercase();
    }
    assert_eq!(doc.title(), "T");
    assert_eq!(doc.tags(), &[5u8][..]);
    assert_eq!(doc.body(), &[2u8, 6][..]);
    assert_eq!(doc.note(), Some("N"));
    assert_eq!(doc.labels(), Some(&[7u8][..]));
    assert_eq!(doc.extra(), Some("E"));
  }

  // The const views, evaluated by the compiler.
  const EMPTY_STRING: &String = &String::new();
  const EMPTY_VEC: &Vec<u8> = &Vec::new();
  const SOME_NOTE: &Option<String> = &Some(String::new());
  const NO_LABELS: &Option<Vec<u8>> = &None;
  const AS_STR: &str = cview!(String, EMPTY_STRING);
  const AS_SLICE: &[u8] = cview!(Vec<u8>, EMPTY_VEC);
  const NOTE: Option<&str> = cview!(Option<String>, SOME_NOTE);
  const LABELS: Option<&[u8]> = cview!(Option<Vec<u8>>, NO_LABELS);

  const _: () = {
    assert!(AS_STR.is_empty());
    assert!(AS_SLICE.is_empty());
    assert!(NOTE.is_some());
    assert!(LABELS.is_none());
  };

  #[test]
  fn the_heap_const_views_were_evaluated() {
    assert_eq!(AS_STR, "");
    assert_eq!(NOTE, Some(""));
  }

  // The same field types inside a generic struct, as the generated getters will write them.
  struct Generic<T> {
    tags: Vec<T>,
    boxed: Option<Box<T>>,
  }

  impl<T> Generic<T> {
    const fn tags(&self) -> &[T] {
      cview!(Vec<T>, &self.tags)
    }

    const fn boxed(&self) -> Option<&T> {
      cview!(Option<Box<T>>, &self.boxed)
    }

    const fn boxed_mut(&mut self) -> Option<&mut T> {
      cview_mut!(Option<Box<T>>, &mut self.boxed)
    }
  }

  #[test]
  fn const_getters_on_generic_heap_fields() {
    let mut generic = Generic {
      tags: std::vec![1u8, 2],
      boxed: Some(Box::new(3u8)),
    };
    assert_eq!(generic.tags(), &[1, 2]);
    assert_eq!(generic.boxed(), Some(&3));
    if let Some(boxed) = generic.boxed_mut() {
      *boxed = 4;
    }
    assert_eq!(generic.boxed(), Some(&4));
  }
}

#[cfg(feature = "std")]
mod std_types {
  use std::{
    collections::{HashMap, HashSet},
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock, RwLock},
    time::{Instant, SystemTime},
  };

  use super::{const_view, const_view_mut, runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  #[test]
  fn the_std_table() {
    const_in_every_role!(
      Instant,
      SystemTime,
      Mutex<u8>,
      RwLock<u8>,
      OnceLock<u8>,
      HashMap<u8, u8>,
      HashSet<u8>,
    );
    runtime_only!(PathBuf, OsString, Option<PathBuf>);
  }

  #[test]
  fn clocks_are_viewed_by_value() {
    let now = Instant::now();
    assert_eq!(now.view(), now);
    let epoch = SystemTime::UNIX_EPOCH;
    assert_eq!(epoch.view(), SystemTime::UNIX_EPOCH);
  }

  #[test]
  fn locks_and_hash_collections_are_viewed_by_reference() {
    let m = Mutex::new(1u8);
    assert_eq!(*m.view().lock().unwrap(), 1);
    let mut map = HashMap::<u8, u8>::new();
    map.view_mut().insert(1, 2);
    assert_eq!(map.view().len(), 1);
    let mut set = HashSet::<u8>::new();
    set.view_ref_mut().insert(1);
    assert_eq!(set.view_ref().len(), 1);
  }

  #[test]
  fn paths_and_os_strings_view_through_deref() {
    let mut path = PathBuf::from("a/b");
    assert_eq!(path.view(), Path::new("a/b"));
    let same: &mut Path = path.view_mut();
    assert_eq!(&*same, Path::new("a/b"));
    let mut os = OsString::from("ab");
    assert_eq!(os.view(), OsStr::new("ab"));
    os.view_mut().make_ascii_uppercase();
    assert_eq!(os, "AB");
  }
}

mod viewable_trait_object_lifetime {
  use crate::{Viewable, ViewableMut};

  trait Local {
    fn tag(&self) -> u8;
  }

  struct Item(u8);

  impl Local for Item {
    fn tag(&self) -> u8 {
      self.0
    }
  }

  crate::viewable! {
    runtime impl [] dyn Local {
      view<'a>(v) -> &'a (dyn Local + 'static) { v }
      view_ref<'a>(v) -> &'a (dyn Local + 'static) { v }
      view_mut<'a>(v) -> &'a mut (dyn Local + 'static) { v }
      view_ref_mut<'a>(v) -> &'a mut (dyn Local + 'static) { v }
    }
  }

  #[test]
  fn viewable_preserves_static_default_bound_on_trait_object() {
    let mut item = Item(9);
    let obj: &mut (dyn Local + 'static) = &mut item;
    let shared: &(dyn Local + 'static) = <dyn Local as Viewable>::view(obj);
    assert_eq!(shared.tag(), 9);
    let shared_ref: &(dyn Local + 'static) = <dyn Local as Viewable>::view_ref(obj);
    assert_eq!(shared_ref.tag(), 9);
    let mut_view: &mut (dyn Local + 'static) = <dyn Local as ViewableMut>::view_mut(obj);
    assert_eq!(mut_view.tag(), 9);
    let mut_ref: &mut (dyn Local + 'static) = <dyn Local as ViewableMut>::view_ref_mut(obj);
    assert_eq!(mut_ref.tag(), 9);
  }
}

mod unsized_tails_in_tuples_cells_and_locks {
  use core::cell::{Cell, RefCell};

  use crate::{ConstViewable, ConstViewableMut, Viewable, ViewableMut};

  fn view_unsized_tuple(t: &(u8, [u8])) -> &(u8, [u8]) {
    <(u8, [u8]) as Viewable>::view(t)
  }

  fn view_unsized_tuple_mut(t: &mut (str,)) -> &mut (str,) {
    <(str,) as ViewableMut>::view_mut(t)
  }

  const fn const_view_unsized_cell(c: &Cell<[u8]>) -> &Cell<[u8]> {
    <<Cell<[u8]> as ConstViewable>::Viewer>::view(&<Cell<[u8]> as ConstViewable>::VIEWER, c)
  }

  const fn const_view_unsized_refcell_mut(c: &mut RefCell<str>) -> &mut RefCell<str> {
    <<RefCell<str> as ConstViewableMut>::ViewerMut>::view_mut(
      &<RefCell<str> as ConstViewableMut>::VIEWER_MUT,
      c,
    )
  }

  #[cfg(feature = "std")]
  fn view_unsized_locks<'a>(
    m: &'a std::sync::Mutex<[u8]>,
    rw: &'a mut std::sync::RwLock<str>,
  ) -> (&'a std::sync::Mutex<[u8]>, &'a mut std::sync::RwLock<str>) {
    (
      <std::sync::Mutex<[u8]> as Viewable>::view(m),
      <std::sync::RwLock<str> as ViewableMut>::view_mut(rw),
    )
  }

  #[test]
  fn unsized_tuple_cell_and_lock_impls_exist() {
    let _ = view_unsized_tuple as fn(&(u8, [u8])) -> &(u8, [u8]);
    let _ = view_unsized_tuple_mut as fn(&mut (str,)) -> &mut (str,);
    let _ = const_view_unsized_cell as fn(&Cell<[u8]>) -> &Cell<[u8]>;
    let _ = const_view_unsized_refcell_mut as fn(&mut RefCell<str>) -> &mut RefCell<str>;
    #[cfg(feature = "std")]
    {
      let m: Box<std::sync::Mutex<[u8]>> = Box::new(std::sync::Mutex::new([1_u8, 2]));
      let m_unsized: &std::sync::Mutex<[u8]> = &m;
      let mut rw: Box<std::sync::RwLock<[u8]>> = Box::new(std::sync::RwLock::new([3_u8]));
      let _ = <std::sync::Mutex<[u8]> as Viewable>::view(m_unsized);
      let _ = <std::sync::RwLock<[u8]> as ViewableMut>::view_mut(&mut rw);
      let _ = view_unsized_locks;
    }
  }
}

mod ecosystem;
