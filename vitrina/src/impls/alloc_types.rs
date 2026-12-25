//! The impls for the heap types: they need `alloc` or `std`.

use core::ffi::CStr;
use std::{
  borrow::{Cow, ToOwned},
  boxed::Box,
  collections::{BTreeMap, BTreeSet, BinaryHeap, LinkedList, VecDeque},
  ffi::CString,
  rc::Rc,
  string::String,
  vec::Vec,
};

use crate::{
  BoxMutViewer, BoxViewer, ConstOptionViewable, ConstOptionViewableMut, ConstViewable,
  ConstViewableMut, OptionBoxMutViewer, OptionBoxViewer, OptionSliceMutViewer, OptionSliceViewer,
  OptionStrMutViewer, OptionStrViewer, SliceMutViewer, SliceViewer, StrMutViewer, StrViewer,
  Viewable, ViewableMut,
};

// `String`: the view is `&str`, and the mutable view `&mut str`.
impl Viewable for String {
  type View<'a>
    = &'a str
  where
    Self: 'a;
  type Ref<'a>
    = &'a String
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    self
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self
  }
}

impl ViewableMut for String {
  type ViewMut<'a>
    = &'a mut str
  where
    Self: 'a;
  type RefMut<'a>
    = &'a mut String
  where
    Self: 'a;

  fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
    self
  }

  fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
    self
  }
}

impl ConstViewable for String {
  type Viewer = StrViewer;

  const VIEWER: StrViewer = StrViewer;
}

impl ConstViewableMut for String {
  type ViewerMut = StrMutViewer;

  const VIEWER_MUT: StrMutViewer = StrMutViewer;
}

impl ConstOptionViewable for String {
  type OptionViewer = OptionStrViewer;

  const OPTION_VIEWER: OptionStrViewer = OptionStrViewer;
}

impl ConstOptionViewableMut for String {
  type OptionViewerMut = OptionStrMutViewer;

  const OPTION_VIEWER_MUT: OptionStrMutViewer = OptionStrMutViewer;
}

// `Vec<T>` (or `Vec<T, A>` under `allocator_api`): the view is `&[T]`, and the mutable view
// `&mut [T]`.
macro_rules! impl_vec_views {
  ([$($g:tt)*] $vec:ty) => {
    impl<$($g)*> Viewable for $vec {
      type View<'a>
        = &'a [T]
      where
        Self: 'a;
      type Ref<'a>
        = &'a $vec
      where
        Self: 'a;

      fn view(&self) -> <Self as Viewable>::View<'_> {
        self
      }

      fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
        self
      }
    }

    impl<$($g)*> ViewableMut for $vec {
      type ViewMut<'a>
        = &'a mut [T]
      where
        Self: 'a;
      type RefMut<'a>
        = &'a mut $vec
      where
        Self: 'a;

      fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
        self
      }

      fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
        self
      }
    }

    impl<$($g)*> ConstViewable for $vec {
      type Viewer = SliceViewer;

      const VIEWER: SliceViewer = SliceViewer;
    }

    impl<$($g)*> ConstViewableMut for $vec {
      type ViewerMut = SliceMutViewer;

      const VIEWER_MUT: SliceMutViewer = SliceMutViewer;
    }

    impl<$($g)*> ConstOptionViewable for $vec {
      type OptionViewer = OptionSliceViewer;

      const OPTION_VIEWER: OptionSliceViewer = OptionSliceViewer;
    }

    impl<$($g)*> ConstOptionViewableMut for $vec {
      type OptionViewerMut = OptionSliceMutViewer;

      const OPTION_VIEWER_MUT: OptionSliceMutViewer = OptionSliceMutViewer;
    }
  };
}

#[cfg(not(feature = "allocator_api"))]
impl_vec_views!([T] Vec<T>);
#[cfg(feature = "allocator_api")]
impl_vec_views!([T, A: core::alloc::Allocator] Vec<T, A>);

// `Box<T>` (or `Box<T, A>` under `allocator_api`): the view is `&T`, and the mutable view `&mut T`.
// `Box<str>` and `Box<[T]>` are the instances `T = str` and `T = [T]`, and need no impl of their
// own.
macro_rules! impl_box_views {
  ([$($g:tt)*] $boxed:ty) => {
    #[allow(clippy::borrowed_box)]
    impl<$($g)*> Viewable for $boxed {
      type View<'a>
        = &'a T
      where
        Self: 'a;
      type Ref<'a>
        = &'a $boxed
      where
        Self: 'a;

      fn view(&self) -> <Self as Viewable>::View<'_> {
        self
      }

      fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
        self
      }
    }

    impl<$($g)*> ViewableMut for $boxed {
      type ViewMut<'a>
        = &'a mut T
      where
        Self: 'a;
      type RefMut<'a>
        = &'a mut $boxed
      where
        Self: 'a;

      fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
        self
      }

      fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
        self
      }
    }

    impl<$($g)*> ConstViewable for $boxed {
      type Viewer = BoxViewer;

      const VIEWER: BoxViewer = BoxViewer;
    }

    impl<$($g)*> ConstViewableMut for $boxed {
      type ViewerMut = BoxMutViewer;

      const VIEWER_MUT: BoxMutViewer = BoxMutViewer;
    }

    impl<$($g)*> ConstOptionViewable for $boxed {
      type OptionViewer = OptionBoxViewer;

      const OPTION_VIEWER: OptionBoxViewer = OptionBoxViewer;
    }

    impl<$($g)*> ConstOptionViewableMut for $boxed {
      type OptionViewerMut = OptionBoxMutViewer;

      const OPTION_VIEWER_MUT: OptionBoxMutViewer = OptionBoxMutViewer;
    }
  };
}

#[cfg(not(feature = "allocator_api"))]
impl_box_views!([T: ?Sized] Box<T>);
#[cfg(feature = "allocator_api")]
impl_box_views!([T: ?Sized, A: core::alloc::Allocator] Box<T, A>);

// `Rc<T>`: the view is `&T`, but `Deref` is not `const`, so only the mutable side, `&mut Rc<T>`,
// has a const view.
impl<T: ?Sized> Viewable for Rc<T> {
  type View<'a>
    = &'a T
  where
    Self: 'a;
  type Ref<'a>
    = &'a Rc<T>
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    self
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self
  }
}

write_ref!([T: ?Sized] Rc<T>);
option_write_ref!([T: ?Sized] Rc<T>);

// `Arc<T>`: as `Rc<T>`, on the targets that have pointer-width atomics.
#[cfg(target_has_atomic = "ptr")]
mod arc {
  use std::sync::Arc;

  use crate::Viewable;

  impl<T: ?Sized> Viewable for Arc<T> {
    type View<'a>
      = &'a T
    where
      Self: 'a;
    type Ref<'a>
      = &'a Arc<T>
    where
      Self: 'a;

    fn view(&self) -> <Self as Viewable>::View<'_> {
      self
    }

    fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
      self
    }
  }

  write_ref!([T: ?Sized] Arc<T>);
  option_write_ref!([T: ?Sized] Arc<T>);
}

// `Cow<'b, B>`: as `Rc<T>`, the view is `&B` and only the mutable side has a const view.
impl<'b, B: ?Sized + ToOwned> Viewable for Cow<'b, B> {
  type View<'a>
    = &'a B
  where
    Self: 'a;
  type Ref<'a>
    = &'a Cow<'b, B>
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    self
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self
  }
}

write_ref!(['b, B: ?Sized + ToOwned] Cow<'b, B>);
option_write_ref!(['b, B: ?Sized + ToOwned] Cow<'b, B>);

// `CString`: the view is `&CStr`, which `Deref` provides and a `const fn` cannot call. A `CStr`
// has no useful mutable view, so the mutable side is `&mut CString`.
impl Viewable for CString {
  type View<'a>
    = &'a CStr
  where
    Self: 'a;
  type Ref<'a>
    = &'a CString
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    self
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self
  }
}

write_ref!([] CString);
option_write_ref!([] CString);

// The collections: the view is `&Self`.
ref_types!(
  [K, V] BTreeMap<K, V>,
  [T] BTreeSet<T>,
  [T] VecDeque<T>,
  [T] LinkedList<T>,
  [T] BinaryHeap<T>,
);
