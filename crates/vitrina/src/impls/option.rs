//! The impls for `Option<T>`.
//!
//! The runtime views come from the inner type's, and are never a reference to the `Option`
//! itself. The const views are the blanket impls that forward `ConstOptionViewable` and
//! `ConstOptionViewableMut`: they are written for the inner type, next to its other impls.

use crate::{
  ConstOptionViewable, ConstOptionViewableMut, ConstViewable, ConstViewableMut, Optional, View,
  ViewMut, Viewable, ViewableMut,
};

impl<T> Optional for Option<T> {
  type Inner = T;
}

impl<T: Viewable> Viewable for Option<T> {
  type View<'a>
    = Option<View<'a, T>>
  where
    Self: 'a;
  type Ref<'a>
    = Option<&'a T>
  where
    Self: 'a;

  // A `match`, not `Option::map(T::view)`: a function item for a GAT method needs `T: 'x` for every
  // `'x`, which Rust 1.87 cannot prove.
  #[allow(clippy::manual_map)]
  fn view(&self) -> <Self as Viewable>::View<'_> {
    match self {
      Some(inner) => Some(<T as Viewable>::view(inner)),
      None => None,
    }
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self.as_ref()
  }
}

impl<T: ViewableMut> ViewableMut for Option<T> {
  type ViewMut<'a>
    = Option<ViewMut<'a, T>>
  where
    Self: 'a;
  type RefMut<'a>
    = Option<&'a mut T>
  where
    Self: 'a;

  #[allow(clippy::manual_map)]
  fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
    match self {
      Some(inner) => Some(<T as ViewableMut>::view_mut(inner)),
      None => None,
    }
  }

  fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
    self.as_mut()
  }
}

impl<T: ConstOptionViewable> ConstViewable for Option<T> {
  type Viewer = T::OptionViewer;

  const VIEWER: T::OptionViewer = T::OPTION_VIEWER;
}

impl<T: ConstOptionViewableMut> ConstViewableMut for Option<T> {
  type ViewerMut = T::OptionViewerMut;

  const VIEWER_MUT: T::OptionViewerMut = T::OPTION_VIEWER_MUT;
}
