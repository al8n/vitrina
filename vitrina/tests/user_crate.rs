//! The runtime as a downstream crate sees it.
//!
//! This crate implements the traits for its own types, as a derive will, which the orphan rule
//! allows only through the inner-type traits for `Option`. It also keeps a blanket trait in scope
//! that has the viewers' method names, to show that a getter written the way the generated ones
//! are does not resolve to it.

use vitrina::{
  ConstOptionViewable, ConstOptionViewableMut, ConstViewable, ConstViewableMut, CopyViewer,
  OptionCopyViewer, OptionRefMutViewer, OptionRefViewer, RefMutViewer, RefViewer, View, ViewMut,
  Viewable, ViewableMut,
};

// A trait in the user's scope that every type implements, with methods named like the viewers'.
// With method syntax a call would resolve to it, since a by-value `self` is tried before a
// borrow. Nothing here uses method syntax on a viewer.
#[allow(dead_code)]
trait Lens: Sized {
  fn view<A>(self, _value: A) -> u8 {
    0
  }

  fn view_ref<A>(self, _value: A) -> u8 {
    0
  }

  fn view_mut<A>(self, _value: A) -> u8 {
    0
  }

  fn view_ref_mut<A>(self, _value: A) -> u8 {
    0
  }
}

impl<T> Lens for T {}

// What a derive writes for a type with the default view, a reference to itself.
struct User {
  id: u32,
}

impl Viewable for User {
  type View<'a>
    = &'a User
  where
    Self: 'a;
  type Ref<'a>
    = &'a User
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    self
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self
  }
}

impl ViewableMut for User {
  type ViewMut<'a>
    = &'a mut User
  where
    Self: 'a;
  type RefMut<'a>
    = &'a mut User
  where
    Self: 'a;

  fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
    self
  }

  fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
    self
  }
}

impl ConstViewable for User {
  type Viewer = RefViewer<User>;

  const VIEWER: RefViewer<User> = RefViewer::new();
}

impl ConstViewableMut for User {
  type ViewerMut = RefMutViewer<User>;

  const VIEWER_MUT: RefMutViewer<User> = RefMutViewer::new();
}

impl ConstOptionViewable for User {
  type OptionViewer = OptionRefViewer<User>;

  const OPTION_VIEWER: OptionRefViewer<User> = OptionRefViewer::new();
}

impl ConstOptionViewableMut for User {
  type OptionViewerMut = OptionRefMutViewer<User>;

  const OPTION_VIEWER_MUT: OptionRefMutViewer<User> = OptionRefMutViewer::new();
}

// What a derive writes for a `Copy` type under `view = copy`.
#[derive(Clone, Copy)]
struct Meters(u32);

impl Viewable for Meters {
  type View<'a>
    = Meters
  where
    Self: 'a;
  type Ref<'a>
    = &'a Meters
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    *self
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self
  }
}

impl ConstViewable for Meters {
  type Viewer = CopyViewer<Meters>;

  const VIEWER: CopyViewer<Meters> = CopyViewer::new();
}

impl ConstOptionViewable for Meters {
  type OptionViewer = OptionCopyViewer<Meters>;

  const OPTION_VIEWER: OptionCopyViewer<Meters> = OptionCopyViewer::new();
}

// A generic type of this crate, with `viewable!`.
struct Grid<T> {
  cells: [T; 2],
}

vitrina::viewable! {
  impl [T] Grid<T> {
    view(grid) -> &'a Grid<T> { grid }
    view_ref(grid) -> &'a Grid<T> { grid }
    view_mut(grid) -> &'a mut Grid<T> { grid }
    view_ref_mut(grid) -> &'a mut Grid<T> { grid }
  }
}

// `viewable!` also writes `ConstOptionViewable` and `ConstOptionViewableMut`, so `Option<Grid<T>>`
// has a const view with no impl of this crate's own. The view of `Label` is not a reference to it.
struct Label(&'static str);

vitrina::viewable! {
  impl [] Label {
    view(label) -> &'static str { label.0 }
    view_ref(label) -> &'a Label { label }
    view_mut(label) -> &'a mut &'static str { &mut label.0 }
    view_ref_mut(label) -> &'a mut Label { label }
  }
}

// A result type may say `Self`, as the trait impl reads it: the hidden function that holds a body
// returns the trait's associated type, in each mode.
struct Itself(u8);

vitrina::viewable! {
  impl [] Itself {
    view(v) -> &'a Self { v }
    view_ref(r) -> &'a Self { r }
    view_mut(m) -> &'a mut Self { m }
    view_ref_mut(rm) -> &'a mut Self { rm }
  }
}

struct ItselfConstMut(u8);

vitrina::viewable! {
  const_mut impl [] ItselfConstMut {
    view(v) -> &'a Self { v }
    view_ref(r) -> &'a Self { r }
    view_mut(m) -> &'a mut Self { m }
    view_ref_mut(rm) -> &'a mut Self { rm }
  }
}

struct ItselfRuntime(u8);

vitrina::viewable! {
  runtime impl [] ItselfRuntime {
    view(v) -> &'a Self { v }
    view_ref(r) -> &'a Self { r }
    view_mut(m) -> &'a mut Self { m }
    view_ref_mut(rm) -> &'a mut Self { rm }
  }
}

// A predicate may say `Self`, as the trait impls read it: the hidden functions and the viewers,
// where `Self` is not the type, get the type in its place, in a group too.
trait Marker {}

#[derive(Clone, Copy)]
struct Marked<T>(T);

impl<T> Marker for Marked<T> {}

vitrina::viewable! {
  impl [T: Copy] Marked<T> where [Self: Marker, (Self, u8): Copy] {
    view(v) -> &'a Self { v }
    view_ref(r) -> &'a Self { r }
    view_mut(m) -> &'a mut Self { m }
    view_ref_mut(rm) -> &'a mut Self { rm }
  }
}

struct MarkedConstMut<T>(T);

impl<T> Marker for MarkedConstMut<T> {}

vitrina::viewable! {
  const_mut impl [T] MarkedConstMut<T> where [Self: Marker] {
    view(v) -> &'a Self { v }
    view_ref(r) -> &'a Self { r }
    view_mut(m) -> &'a mut Self { m }
    view_ref_mut(rm) -> &'a mut Self { rm }
  }
}

struct MarkedRuntime<T: ?Sized>(T);

impl<T: ?Sized> Marker for MarkedRuntime<T> {}

vitrina::viewable! {
  runtime impl [T: ?Sized] MarkedRuntime<T> where [Self: Marker] {
    view(v) -> &'a Self { v }
    view_ref(r) -> &'a Self { r }
    view_mut(m) -> &'a mut Self { m }
    view_ref_mut(rm) -> &'a mut Self { rm }
  }
}

// The getters, written as generated code writes them: by path, with no method syntax and no bound
// on a field type that mentions a type parameter.
struct Post<T> {
  author: Option<User>,
  length: Meters,
  reach: Option<Meters>,
  grid: Grid<T>,
  maybe_grid: Option<Grid<T>>,
  label: Option<Label>,
}

impl<T> Post<T> {
  const fn author(&self) -> View<'_, Option<User>> {
    <<Option<User> as ConstViewable>::Viewer>::view(
      &<Option<User> as ConstViewable>::VIEWER,
      &self.author,
    )
  }

  const fn author_mut(&mut self) -> ViewMut<'_, Option<User>> {
    <<Option<User> as ConstViewableMut>::ViewerMut>::view_mut(
      &<Option<User> as ConstViewableMut>::VIEWER_MUT,
      &mut self.author,
    )
  }

  const fn length(&self) -> View<'_, Meters> {
    <<Meters as ConstViewable>::Viewer>::view(&<Meters as ConstViewable>::VIEWER, &self.length)
  }

  const fn reach(&self) -> View<'_, Option<Meters>> {
    <<Option<Meters> as ConstViewable>::Viewer>::view(
      &<Option<Meters> as ConstViewable>::VIEWER,
      &self.reach,
    )
  }

  const fn grid(&self) -> View<'_, Grid<T>> {
    <<Grid<T> as ConstViewable>::Viewer>::view(&<Grid<T> as ConstViewable>::VIEWER, &self.grid)
  }

  const fn label(&self) -> View<'_, Option<Label>> {
    <<Option<Label> as ConstViewable>::Viewer>::view(
      &<Option<Label> as ConstViewable>::VIEWER,
      &self.label,
    )
  }

  const fn label_mut(&mut self) -> ViewMut<'_, Option<Label>> {
    <<Option<Label> as ConstViewableMut>::ViewerMut>::view_mut(
      &<Option<Label> as ConstViewableMut>::VIEWER_MUT,
      &mut self.label,
    )
  }

  const fn maybe_grid(&self) -> View<'_, Option<Grid<T>>> {
    <<Option<Grid<T>> as ConstViewable>::Viewer>::view(
      &<Option<Grid<T>> as ConstViewable>::VIEWER,
      &self.maybe_grid,
    )
  }
}

fn post() -> Post<u8> {
  Post {
    author: Some(User { id: 7 }),
    length: Meters(3),
    reach: Some(Meters(4)),
    grid: Grid { cells: [1, 2] },
    maybe_grid: None,
    label: Some(Label("first")),
  }
}

#[test]
fn an_option_of_a_user_type_has_a_const_view() {
  let mut post = post();
  assert_eq!(post.author().map(|user| user.id), Some(7));
  if let Some(user) = post.author_mut() {
    user.id = 8;
  }
  assert_eq!(post.author().map(|user| user.id), Some(8));
}

#[test]
fn a_copy_type_is_viewed_by_value() {
  let post = post();
  assert_eq!(post.length().0, 3);
  assert_eq!(post.reach().map(|meters| meters.0), Some(4));
}

#[test]
fn generic_getters_need_no_bound_on_the_field_type() {
  let mut post = post();
  assert_eq!(post.grid().cells, [1, 2]);
  assert!(post.maybe_grid().is_none());
  post.maybe_grid = Some(Grid { cells: [3, 4] });
  assert_eq!(post.maybe_grid().map(|grid| grid.cells), Some([3, 4]));
}

#[test]
fn a_viewable_type_inside_an_option_is_read_in_a_const_fn() {
  let mut post = post();
  assert_eq!(post.label(), Some("first"));
  if let Some(label) = post.label_mut() {
    *label = "second";
  }
  assert_eq!(post.label(), Some("second"));
  post.label = None;
  assert_eq!(post.label(), None);
}

#[test]
fn a_projection_may_return_self() {
  let mut itself = Itself(1);
  <Itself as ViewableMut>::view_mut(&mut itself).0 = 2;
  assert_eq!(<Itself as Viewable>::view(&itself).0, 2);
  let mut halfway = ItselfConstMut(3);
  <ItselfConstMut as ViewableMut>::view_ref_mut(&mut halfway).0 = 4;
  assert_eq!(<ItselfConstMut as Viewable>::view_ref(&halfway).0, 4);
  let mut anywhere = ItselfRuntime(5);
  <ItselfRuntime as ViewableMut>::view_mut(&mut anywhere).0 = 6;
  assert_eq!(<ItselfRuntime as Viewable>::view(&anywhere).0, 6);
}

#[test]
fn a_predicate_may_say_self() {
  const fn read(marked: &Marked<u8>) -> u8 {
    <<Marked<u8> as ConstViewable>::Viewer>::view(&<Marked<u8> as ConstViewable>::VIEWER, marked).0
  }
  assert_eq!(read(&Marked(1)), 1);
  let mut halfway = MarkedConstMut(2_u8);
  <MarkedConstMut<u8> as ViewableMut>::view_mut(&mut halfway).0 = 3;
  assert_eq!(<MarkedConstMut<u8> as Viewable>::view(&halfway).0, 3);
  let anywhere = MarkedRuntime(4_u8);
  assert_eq!(<MarkedRuntime<u8> as Viewable>::view_ref(&anywhere).0, 4);
}

// The viewers' constructors are `const`, so that an associated constant can be written in a crate
// that does not own them.
const REF_VIEWER: RefViewer<str> = RefViewer::new();
const COPY_VIEWER: CopyViewer<u8> = CopyViewer::new();
const COPIED: u8 = CopyViewer::<u8>::view(&COPY_VIEWER, &5);
const REFERENCED: &str = RefViewer::<str>::view(&REF_VIEWER, "q");

const _: () = assert!(COPIED == 5 && REFERENCED.len() == 1);

#[test]
fn the_generic_viewers_have_const_constructors() {
  assert_eq!(COPIED, 5);
  assert_eq!(REFERENCED, "q");
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod heap {
  use std::vec::Vec;

  use vitrina::{ConstViewable, View, Viewable};

  use super::User;

  struct Team {
    members: Vec<User>,
  }

  impl Team {
    const fn members(&self) -> View<'_, Vec<User>> {
      <<Vec<User> as ConstViewable>::Viewer>::view(
        &<Vec<User> as ConstViewable>::VIEWER,
        &self.members,
      )
    }
  }

  #[test]
  fn a_vec_of_user_types_views_as_a_slice() {
    let team = Team {
      members: std::vec![User { id: 1 }, User { id: 2 }],
    };
    assert_eq!(team.members().len(), 2);
    assert_eq!(<Vec<User> as Viewable>::view(&team.members)[1].id, 2);
  }
}
