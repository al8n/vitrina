//! The view impls vitrina ships, one module per tier.
//!
//! Every type's four roles come from the small macros below, so that a row of the table is one
//! line. A role that a type does not have in a `const fn` is written by hand next to the type.

// `read_ref!`: the view of `$ty` is `&Self`, in a `const fn` too. `$ty` is written once, and the
// bracket holds the generics of the impl.
macro_rules! read_ref {
  ([$($g:tt)*] $ty:ty) => {
    impl<$($g)*> $crate::Viewable for $ty {
      type View<'a> = &'a $ty where Self: 'a;
      type Ref<'a> = &'a $ty where Self: 'a;

      fn view(&self) -> <Self as $crate::Viewable>::View<'_> {
        self
      }

      fn view_ref(&self) -> <Self as $crate::Viewable>::Ref<'_> {
        self
      }
    }

    impl<$($g)*> $crate::ConstViewable for $ty {
      type Viewer = $crate::RefViewer<$ty>;

      const VIEWER: $crate::RefViewer<$ty> = $crate::RefViewer::new();
    }
  };
}

// `read_copy!`: the view of `$ty` is a copy of it, in a `const fn` too. The storage is `&Self`.
macro_rules! read_copy {
  ([$($g:tt)*] $ty:ty) => {
    impl<$($g)*> $crate::Viewable for $ty {
      type View<'a> = $ty where Self: 'a;
      type Ref<'a> = &'a $ty where Self: 'a;

      fn view(&self) -> <Self as $crate::Viewable>::View<'_> {
        *self
      }

      fn view_ref(&self) -> <Self as $crate::Viewable>::Ref<'_> {
        self
      }
    }

    impl<$($g)*> $crate::ConstViewable for $ty {
      type Viewer = $crate::CopyViewer<$ty>;

      const VIEWER: $crate::CopyViewer<$ty> = $crate::CopyViewer::new();
    }
  };
}

// `write_ref!`: the mutable view of `$ty` is `&mut Self`, in a `const fn` too. `ViewableMut`
// needs `Viewable`, so the read side is written by one of the macros above or by hand.
macro_rules! write_ref {
  ([$($g:tt)*] $ty:ty) => {
    impl<$($g)*> $crate::ViewableMut for $ty {
      type ViewMut<'a> = &'a mut $ty where Self: 'a;
      type RefMut<'a> = &'a mut $ty where Self: 'a;

      fn view_mut(&mut self) -> <Self as $crate::ViewableMut>::ViewMut<'_> {
        self
      }

      fn view_ref_mut(&mut self) -> <Self as $crate::ViewableMut>::RefMut<'_> {
        self
      }
    }

    impl<$($g)*> $crate::ConstViewableMut for $ty {
      type ViewerMut = $crate::RefMutViewer<$ty>;

      const VIEWER_MUT: $crate::RefMutViewer<$ty> = $crate::RefMutViewer::new();
    }
  };
}

// The `Option<$ty>` const impls. `$ty` must be `Sized`, so `str` and `[T]` have none.

// The mutable view of `Option<$ty>` for a `$ty` whose mutable view is `&mut Self`.
macro_rules! option_write_ref {
  ([$($g:tt)*] $ty:ty) => {
    impl<$($g)*> $crate::ConstOptionViewableMut for $ty {
      type OptionViewerMut = $crate::OptionRefMutViewer<$ty>;

      const OPTION_VIEWER_MUT: $crate::OptionRefMutViewer<$ty> =
        $crate::OptionRefMutViewer::new();
    }
  };
}

// The view of `Option<$ty>` for a `$ty` whose view is `&Self`, and its mutable view.
macro_rules! option_ref {
  ([$($g:tt)*] $ty:ty) => {
    impl<$($g)*> $crate::ConstOptionViewable for $ty {
      type OptionViewer = $crate::OptionRefViewer<$ty>;

      const OPTION_VIEWER: $crate::OptionRefViewer<$ty> = $crate::OptionRefViewer::new();
    }

    option_write_ref!([$($g)*] $ty);
  };
}

// The view of `Option<$ty>` for a `$ty` whose view is a copy, and its mutable view.
macro_rules! option_copy {
  ([$($g:tt)*] $ty:ty) => {
    impl<$($g)*> $crate::ConstOptionViewable for $ty {
      type OptionViewer = $crate::OptionCopyViewer<$ty>;

      const OPTION_VIEWER: $crate::OptionCopyViewer<$ty> = $crate::OptionCopyViewer::new();
    }

    option_write_ref!([$($g)*] $ty);
  };
}

// A type viewed as `&Self`, with every role in a `const fn`.
macro_rules! ref_type {
  ([$($g:tt)*] $ty:ty) => {
    read_ref!([$($g)*] $ty);
    write_ref!([$($g)*] $ty);
    option_ref!([$($g)*] $ty);
  };
}

// A `Copy` type viewed as a copy of itself, with every role in a `const fn`.
macro_rules! copy_type {
  ([$($g:tt)*] $ty:ty) => {
    read_copy!([$($g)*] $ty);
    write_ref!([$($g)*] $ty);
    option_copy!([$($g)*] $ty);
  };
}

// `ref_type!` for each type in a list: `ref_types!([] AtomicU8, [T] Cell<T>)`.
macro_rules! ref_types {
  ($([$($g:tt)*] $ty:ty),+ $(,)?) => {
    $( ref_type!([$($g)*] $ty); )+
  };
}

// `copy_type!` for each non-generic type in a list.
macro_rules! copy_types {
  ($($ty:ty),+ $(,)?) => {
    $( copy_type!([] $ty); )+
  };
}

mod core_types;
mod ecosystem;
mod option;

#[cfg(any(feature = "std", feature = "alloc"))]
mod alloc_types;

#[cfg(feature = "std")]
mod std_types;

#[cfg(test)]
mod tests;
