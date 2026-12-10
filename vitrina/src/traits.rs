//! The view traits, the `Option` traits and the aliases that name their associated types.

/// The most effective read-only view of a value.
///
/// A type that implements it says what a generated getter returns for a field of that type, so a
/// getter never has to guess a type from its spelling. The two roles are:
///
/// - `View` is the view, `x()`: `&str` for `String`, `&[T]` for `Vec<T>`, `Option<&str>` for
///   `Option<String>`, and the value itself for a `Copy` scalar.
/// - `Ref` is the storage, read, `x_ref()`: `&'a Self` for almost every type, and `Option<&'a T>`
///   for `Option<T>`, never `&Option<T>`.
///
/// Every impl states both associated types, because stable Rust has no associated-type defaults.
/// Use `viewable!` to write the impls of a type of your own.
#[diagnostic::on_unimplemented(
  message = "`{Self}` has no `vitrina::Viewable` impl",
  note = "use `get(by = ref)` or `get(by = copy)` on this field or on the type, or pin the view with `get(type = ..., fn = ...)`; an `Option` field takes `get(by = as_ref)` and a type parameter takes `bound = ...`"
)]
pub trait Viewable {
  /// The view: `x()`.
  type View<'a>
  where
    Self: 'a;

  /// The storage, read: `x_ref()`. `&'a Self` for almost every type and `Option<&'a T>` for
  /// `Option<T>`.
  type Ref<'a>
  where
    Self: 'a;

  /// Returns the view of `self`.
  fn view(&self) -> Self::View<'_>;

  /// Returns the storage of `self`, by reference.
  fn view_ref(&self) -> Self::Ref<'_>;
}

/// The mutable side of [`Viewable`]: `x_mut()` and `x_ref_mut()`.
///
/// - `ViewMut` is the mutable view: `&mut [T]` for `Vec<T>`, `&mut str` for `String`,
///   `Option<ViewMut<T>>` for `Option<T>`, and `&mut T` for a `Copy` scalar.
/// - `RefMut` is the storage, written: `&'a mut Self` for almost every type, and
///   `Option<&'a mut T>` for `Option<T>`, never `&mut Option<T>`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` has no `vitrina::ViewableMut` impl",
  note = "pin the mutable view with `mut(type = ..., fn = ...)`, or write the getter by hand; a type parameter takes `bound = ...`"
)]
pub trait ViewableMut: Viewable {
  /// The mutable view: `x_mut()`.
  type ViewMut<'a>
  where
    Self: 'a;

  /// The storage, written: `x_ref_mut()`.
  type RefMut<'a>
  where
    Self: 'a;

  /// Returns the mutable view of `self`.
  fn view_mut(&mut self) -> Self::ViewMut<'_>;

  /// Returns the storage of `self`, by mutable reference.
  fn view_ref_mut(&mut self) -> Self::RefMut<'_>;
}

/// The view of `T` that [`Viewable`] names: `x()`.
pub type View<'a, T> = <T as Viewable>::View<'a>;

/// The storage of `T`, read, that [`Viewable`] names: `x_ref()`.
pub type Ref<'a, T> = <T as Viewable>::Ref<'a>;

/// The mutable view of `T` that [`ViewableMut`] names: `x_mut()`.
pub type ViewMut<'a, T> = <T as ViewableMut>::ViewMut<'a>;

/// The storage of `T`, written, that [`ViewableMut`] names: `x_ref_mut()`.
pub type RefMut<'a, T> = <T as ViewableMut>::RefMut<'a>;

/// A [`Viewable`] whose views can be taken in a `const fn`.
///
/// A trait method cannot be called in a `const fn` on stable Rust, but an associated constant can
/// be read and an inherent `const fn` can be called on its concrete type. `VIEWER` is a
/// zero-sized `Copy` marker whose type has the inherent methods
///
/// - `const fn view<'a>(&self, value: &'a Self) -> View<'a, Self>` and
/// - `const fn view_ref<'a>(&self, value: &'a Self) -> Ref<'a, Self>`.
///
/// The trait cannot constrain those methods, so a viewer with a wrong signature fails where a
/// getter is generated, never silently. Generated code calls a viewer by path, and never with
/// method syntax, so that a trait in the user's scope cannot take the call over:
///
/// ```text
/// <<T as ConstViewable>::Viewer>::view(&<T as ConstViewable>::VIEWER, &self.field)
/// ```
///
/// `RefViewer` and `CopyViewer` serve a type whose view is a reference to itself or a copy of
/// itself, and `viewable!` writes the viewer of any other type.
#[diagnostic::on_unimplemented(
  message = "`{Self}` has no const view",
  note = "write `get(const = false)` on this field, use `get(by = ref)` / `get(by = copy)`, or pin a const function with `get(type = ..., fn = ..., const)`"
)]
pub trait ConstViewable: Viewable {
  /// The viewer type: a zero-sized `Copy` marker with the inherent methods described on the trait.
  type Viewer: Copy;

  /// The viewer value.
  const VIEWER: Self::Viewer;
}

/// The const counterpart of [`ViewableMut`].
///
/// `VIEWER_MUT` is a zero-sized `Copy` marker whose type has the inherent methods
///
/// - `const fn view_mut<'a>(&self, value: &'a mut Self) -> ViewMut<'a, Self>` and
/// - `const fn view_ref_mut<'a>(&self, value: &'a mut Self) -> RefMut<'a, Self>`.
///
/// `Vec::as_mut_slice` and `String::as_mut_str` are `const` since Rust 1.87, and `Option::as_mut`
/// since 1.83.
#[diagnostic::on_unimplemented(
  message = "`{Self}` has no const mutable view",
  note = "write `mut(const = false)` on this field for the non-const mutable getter, or pin a const function with `mut(type = ..., fn = ..., const)`; a type parameter takes `bound = ...`"
)]
pub trait ConstViewableMut: ViewableMut {
  /// The mutable viewer type: a zero-sized `Copy` marker with the inherent methods described on
  /// the trait.
  type ViewerMut: Copy;

  /// The mutable viewer value.
  const VIEWER_MUT: Self::ViewerMut;
}

/// The `Option` shape, for the method families that need the inner type in a signature.
///
/// It is implemented for `Option<T>` and nothing else, so a bound on it says "this field is an
/// `Option`" without reading the field's spelling.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not an `Option`",
  label = "this type is not an `Option`",
  note = "`option` is written on a field that is not an `Option`; remove the word"
)]
pub trait Optional {
  /// The type inside the `Option`.
  type Inner;
}

/// The type inside the `Option` that [`Optional`] names.
pub type Inner<T> = <T as Optional>::Inner;

/// Gives `Option<Self>` a const view.
///
/// Neither a user's crate nor vitrina can implement [`ConstViewable`] for `Option<UserType>`
/// directly: `Option` is not local to either, and a blanket impl in vitrina would overlap the
/// concrete ones. A trait on the inner type meets the orphan rule instead, and one blanket impl in
/// vitrina forwards it, so `Option<T>` is [`ConstViewable`] exactly when `T` implements this
/// trait.
///
/// `OPTION_VIEWER` is a zero-sized `Copy` marker whose type has the inherent methods of a
/// [`ConstViewable`] viewer, for the type `Option<Self>`. For a type whose view is a reference to
/// itself, `OptionRefViewer<Self>` is that viewer, and `OptionCopyViewer<Self>` serves a `Copy`
/// view.
///
/// A type that derives `Vitrina` gets this impl. A type with a hand-written [`Viewable`] writes it
/// by hand.
#[diagnostic::on_unimplemented(
  message = "`Option<{Self}>` has no const view",
  note = "implement `vitrina::ConstOptionViewable` for `{Self}`, or write `get(const = false)` on this field"
)]
pub trait ConstOptionViewable: Viewable {
  /// The viewer type of `Option<Self>`: a zero-sized `Copy` marker.
  type OptionViewer: Copy;

  /// The viewer value of `Option<Self>`.
  const OPTION_VIEWER: Self::OptionViewer;
}

/// The mutable twin of [`ConstOptionViewable`]: gives `Option<Self>` a const mutable view.
///
/// `OPTION_VIEWER_MUT` is a zero-sized `Copy` marker whose type has the inherent methods of a
/// [`ConstViewableMut`] viewer, for the type `Option<Self>`. For a type whose mutable view is
/// `&mut Self`, `OptionRefMutViewer<Self>` is that viewer.
#[diagnostic::on_unimplemented(
  message = "`Option<{Self}>` has no const mutable view",
  note = "implement `vitrina::ConstOptionViewableMut` for `{Self}`, or write `mut(const = false)` on this field"
)]
pub trait ConstOptionViewableMut: ViewableMut {
  /// The mutable viewer type of `Option<Self>`: a zero-sized `Copy` marker.
  type OptionViewerMut: Copy;

  /// The mutable viewer value of `Option<Self>`.
  const OPTION_VIEWER_MUT: Self::OptionViewerMut;
}
