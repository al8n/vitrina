//! The viewers: zero-sized values whose inherent `const fn`s take a view in a `const fn`.
//!
//! A viewer of an immutable role has `const fn view` and `const fn view_ref`, and a viewer of a
//! mutable role has `const fn view_mut` and `const fn view_ref_mut`. The value comes after
//! `&self`. A [`ConstViewable`](crate::ConstViewable) type names its viewer in an associated type
//! and builds it in an associated constant.

use core::{fmt, marker::PhantomData};

// The impls every generic viewer shares. The viewers are zero-sized and hold a `PhantomData`, so
// none of these traits asks anything of the type parameter, which a derive would.
macro_rules! viewer_traits {
  ($name:ident, [$($g:tt)*], $arg:ty) => {
    impl<$($g)*> $name<$arg> {
      /// Creates the viewer. It is zero-sized and `const`, so an associated constant of a view
      /// trait can be built with it.
      pub const fn new() -> Self {
        Self(PhantomData)
      }
    }

    impl<$($g)*> Clone for $name<$arg> {
      fn clone(&self) -> Self {
        *self
      }
    }

    impl<$($g)*> Copy for $name<$arg> {}

    impl<$($g)*> Default for $name<$arg> {
      fn default() -> Self {
        Self::new()
      }
    }

    impl<$($g)*> fmt::Debug for $name<$arg> {
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(stringify!($name))
      }
    }
  };
}

/// The viewer of a type whose view is a reference to itself.
///
/// `view` and `view_ref` both return `&'a T`.
pub struct RefViewer<T: ?Sized>(PhantomData<fn(&T)>);

viewer_traits!(RefViewer, [T: ?Sized], T);

impl<T: ?Sized> RefViewer<T> {
  /// Returns `value`.
  pub const fn view<'a>(&self, value: &'a T) -> &'a T {
    value
  }

  /// Returns `value`.
  pub const fn view_ref<'a>(&self, value: &'a T) -> &'a T {
    value
  }
}

/// The mutable viewer of a type whose mutable view is a mutable reference to itself.
///
/// `view_mut` and `view_ref_mut` both return `&'a mut T`.
pub struct RefMutViewer<T: ?Sized>(PhantomData<fn(&T)>);

viewer_traits!(RefMutViewer, [T: ?Sized], T);

impl<T: ?Sized> RefMutViewer<T> {
  /// Returns `value`.
  pub const fn view_mut<'a>(&self, value: &'a mut T) -> &'a mut T {
    value
  }

  /// Returns `value`.
  pub const fn view_ref_mut<'a>(&self, value: &'a mut T) -> &'a mut T {
    value
  }
}

/// The viewer of a `Copy` type whose view is a copy of itself.
///
/// `view` returns the value and `view_ref` returns `&'a T`.
pub struct CopyViewer<T>(PhantomData<fn(&T)>);

viewer_traits!(CopyViewer, [T], T);

impl<T: Copy> CopyViewer<T> {
  /// Returns a copy of `value`.
  pub const fn view(&self, value: &T) -> T {
    *value
  }

  /// Returns `value`.
  pub const fn view_ref<'a>(&self, value: &'a T) -> &'a T {
    value
  }
}

/// The viewer of `Option<T>` when `T`'s view is `&'a T`.
///
/// `view` and `view_ref` both return `Option<&'a T>`. `T` may be `?Sized` on the marker itself so
/// dynamically sized types can name `OptionRefViewer<Self>` in `ConstOptionViewable`, while the
/// methods that name `Option<T>` require `T: Sized`.
pub struct OptionRefViewer<T: ?Sized>(PhantomData<fn(&T)>);

viewer_traits!(OptionRefViewer, [T: ?Sized], T);

impl<T> OptionRefViewer<T> {
  /// Returns the value as an `Option` of a reference.
  pub const fn view<'a>(&self, value: &'a Option<T>) -> Option<&'a T> {
    value.as_ref()
  }

  /// Returns the value as an `Option` of a reference.
  pub const fn view_ref<'a>(&self, value: &'a Option<T>) -> Option<&'a T> {
    value.as_ref()
  }
}

/// The mutable viewer of `Option<T>` when `T`'s mutable view is `&'a mut T`.
///
/// `view_mut` and `view_ref_mut` both return `Option<&'a mut T>`. `T` may be `?Sized` on the
/// marker itself so dynamically sized types can name `OptionRefMutViewer<Self>` in
/// `ConstOptionViewableMut`, while the methods that name `Option<T>` require `T: Sized`.
pub struct OptionRefMutViewer<T: ?Sized>(PhantomData<fn(&T)>);

viewer_traits!(OptionRefMutViewer, [T: ?Sized], T);

impl<T> OptionRefMutViewer<T> {
  /// Returns the value as an `Option` of a mutable reference.
  pub const fn view_mut<'a>(&self, value: &'a mut Option<T>) -> Option<&'a mut T> {
    value.as_mut()
  }

  /// Returns the value as an `Option` of a mutable reference.
  pub const fn view_ref_mut<'a>(&self, value: &'a mut Option<T>) -> Option<&'a mut T> {
    value.as_mut()
  }
}

/// The viewer of `Option<T>` when `T`'s view is a copy of itself.
///
/// `view` returns the `Option` by value and `view_ref` returns `Option<&'a T>`.
pub struct OptionCopyViewer<T>(PhantomData<fn(&T)>);

viewer_traits!(OptionCopyViewer, [T], T);

impl<T: Copy> OptionCopyViewer<T> {
  /// Returns a copy of `value`.
  pub const fn view(&self, value: &Option<T>) -> Option<T> {
    *value
  }

  /// Returns the value as an `Option` of a reference.
  pub const fn view_ref<'a>(&self, value: &'a Option<T>) -> Option<&'a T> {
    value.as_ref()
  }
}

/// The viewer of `&'b T`: the view is `&'b T`, the field's own lifetime and not the borrow of the
/// struct that holds it.
///
/// `view` returns `&'b T` and `view_ref` returns `&'a &'b T`. The mutable side of `&'b T` is
/// `RefMutViewer<&'b T>`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BorrowViewer;

// The explicit deref keeps the field's lifetime `'b`; a coercion from `&&'b T` would not.
#[allow(clippy::explicit_auto_deref)]
impl BorrowViewer {
  /// Returns the reference the field holds.
  pub const fn view<'b, T: ?Sized>(&self, value: &&'b T) -> &'b T {
    *value
  }

  /// Returns a reference to the field.
  pub const fn view_ref<'a, 'b, T: ?Sized>(&self, value: &'a &'b T) -> &'a &'b T {
    value
  }
}

/// The viewer of `Option<&'b T>`: the view is `Option<&'b T>`, at the field's own lifetime.
///
/// `view` returns `Option<&'b T>` and `view_ref` returns `Option<&'a &'b T>`.
#[derive(Clone, Copy, Debug, Default)]
pub struct OptionBorrowViewer;

impl OptionBorrowViewer {
  /// Returns the reference the field holds, if any.
  pub const fn view<'b, T: ?Sized>(&self, value: &Option<&'b T>) -> Option<&'b T> {
    *value
  }

  /// Returns a reference to the reference the field holds, if any.
  pub const fn view_ref<'a, 'b, T: ?Sized>(&self, value: &'a Option<&'b T>) -> Option<&'a &'b T> {
    value.as_ref()
  }
}

/// The viewer of `&'b mut T`, read: the view is `&'a T`.
///
/// `view` returns `&'a T` and `view_ref` returns `&'a &'b mut T`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReborrowViewer;

#[allow(clippy::explicit_auto_deref, clippy::borrow_deref_ref)]
impl ReborrowViewer {
  /// Returns a shared reborrow of the value behind the field.
  pub const fn view<'a, T: ?Sized>(&self, value: &'a &mut T) -> &'a T {
    &**value
  }

  /// Returns a reference to the field.
  pub const fn view_ref<'a, 'b, T: ?Sized>(&self, value: &'a &'b mut T) -> &'a &'b mut T {
    value
  }
}

/// The viewer of `&'b mut T`, written: the mutable view is `&'a mut T`.
///
/// `view_mut` returns `&'a mut T` and `view_ref_mut` returns `&'a mut &'b mut T`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReborrowMutViewer;

#[allow(clippy::explicit_auto_deref, clippy::borrow_deref_ref)]
impl ReborrowMutViewer {
  /// Returns a mutable reborrow of the value behind the field.
  pub const fn view_mut<'a, T: ?Sized>(&self, value: &'a mut &mut T) -> &'a mut T {
    &mut **value
  }

  /// Returns a mutable reference to the field.
  pub const fn view_ref_mut<'a, 'b, T: ?Sized>(
    &self,
    value: &'a mut &'b mut T,
  ) -> &'a mut &'b mut T {
    value
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod heap {
  use std::{boxed::Box, string::String, vec::Vec};

  /// The viewer of `String`: the view is `&'a str`.
  ///
  /// `view` returns `&'a str` and `view_ref` returns `&'a String`.
  #[derive(Clone, Copy, Debug, Default)]
  pub struct StrViewer;

  #[allow(clippy::ptr_arg)]
  impl StrViewer {
    /// Returns the string slice of `value`.
    pub const fn view<'a>(&self, value: &'a String) -> &'a str {
      value.as_str()
    }

    /// Returns `value`.
    pub const fn view_ref<'a>(&self, value: &'a String) -> &'a String {
      value
    }
  }

  /// The mutable viewer of `String`: the mutable view is `&'a mut str`.
  ///
  /// `view_mut` returns `&'a mut str` and `view_ref_mut` returns `&'a mut String`.
  #[derive(Clone, Copy, Debug, Default)]
  pub struct StrMutViewer;

  #[allow(clippy::ptr_arg)]
  impl StrMutViewer {
    /// Returns the mutable string slice of `value`.
    pub const fn view_mut<'a>(&self, value: &'a mut String) -> &'a mut str {
      value.as_mut_str()
    }

    /// Returns `value`.
    pub const fn view_ref_mut<'a>(&self, value: &'a mut String) -> &'a mut String {
      value
    }
  }

  /// The viewer of `Vec<T>` (or `Vec<T, A>` with feature `allocator_api`): the view is `&'a [T]`.
  ///
  /// `view` returns `&'a [T]` and `view_ref` returns `&'a Vec<T>` (or `&'a Vec<T, A>`).
  #[derive(Clone, Copy, Debug, Default)]
  pub struct SliceViewer;

  macro_rules! impl_slice_viewer {
    ([$($g:tt)*] $vec:ty) => {
      #[allow(clippy::ptr_arg)]
      impl SliceViewer {
        /// Returns the slice of `value`.
        pub const fn view<'a, $($g)*>(&self, value: &'a $vec) -> &'a [T] {
          value.as_slice()
        }

        /// Returns `value`.
        pub const fn view_ref<'a, $($g)*>(&self, value: &'a $vec) -> &'a $vec {
          value
        }
      }
    };
  }

  #[cfg(not(feature = "allocator_api"))]
  impl_slice_viewer!([T] Vec<T>);
  #[cfg(feature = "allocator_api")]
  impl_slice_viewer!([T, A: core::alloc::Allocator] Vec<T, A>);

  /// The mutable viewer of `Vec<T>` (or `Vec<T, A>` with feature `allocator_api`): the mutable
  /// view is `&'a mut [T]`.
  ///
  /// `view_mut` returns `&'a mut [T]` and `view_ref_mut` returns `&'a mut Vec<T>` (or
  /// `&'a mut Vec<T, A>`).
  #[derive(Clone, Copy, Debug, Default)]
  pub struct SliceMutViewer;

  macro_rules! impl_slice_mut_viewer {
    ([$($g:tt)*] $vec:ty) => {
      #[allow(clippy::ptr_arg)]
      impl SliceMutViewer {
        /// Returns the mutable slice of `value`.
        pub const fn view_mut<'a, $($g)*>(&self, value: &'a mut $vec) -> &'a mut [T] {
          value.as_mut_slice()
        }

        /// Returns `value`.
        pub const fn view_ref_mut<'a, $($g)*>(&self, value: &'a mut $vec) -> &'a mut $vec {
          value
        }
      }
    };
  }

  #[cfg(not(feature = "allocator_api"))]
  impl_slice_mut_viewer!([T] Vec<T>);
  #[cfg(feature = "allocator_api")]
  impl_slice_mut_viewer!([T, A: core::alloc::Allocator] Vec<T, A>);

  /// The viewer of `Box<T>` (or `Box<T, A>` with feature `allocator_api`): the view is `&'a T`.
  ///
  /// `view` returns `&'a T` and `view_ref` returns `&'a Box<T>` (or `&'a Box<T, A>`).
  #[derive(Clone, Copy, Debug, Default)]
  pub struct BoxViewer;

  macro_rules! impl_box_viewer {
    ([$($g:tt)*] $boxed:ty) => {
      #[allow(
        clippy::borrowed_box,
        clippy::explicit_auto_deref,
        clippy::borrow_deref_ref
      )]
      impl BoxViewer {
        /// Returns the value inside the box.
        pub const fn view<'a, $($g)*>(&self, value: &'a $boxed) -> &'a T {
          &**value
        }

        /// Returns `value`.
        pub const fn view_ref<'a, $($g)*>(&self, value: &'a $boxed) -> &'a $boxed {
          value
        }
      }
    };
  }

  #[cfg(not(feature = "allocator_api"))]
  impl_box_viewer!([T: ?Sized] Box<T>);
  #[cfg(feature = "allocator_api")]
  impl_box_viewer!([T: ?Sized, A: core::alloc::Allocator] Box<T, A>);

  /// The mutable viewer of `Box<T>` (or `Box<T, A>` with feature `allocator_api`): the mutable
  /// view is `&'a mut T`.
  ///
  /// `view_mut` returns `&'a mut T` and `view_ref_mut` returns `&'a mut Box<T>` (or
  /// `&'a mut Box<T, A>`).
  #[derive(Clone, Copy, Debug, Default)]
  pub struct BoxMutViewer;

  macro_rules! impl_box_mut_viewer {
    ([$($g:tt)*] $boxed:ty) => {
      #[allow(
        clippy::borrowed_box,
        clippy::explicit_auto_deref,
        clippy::borrow_deref_ref
      )]
      impl BoxMutViewer {
        /// Returns the value inside the box.
        pub const fn view_mut<'a, $($g)*>(&self, value: &'a mut $boxed) -> &'a mut T {
          &mut **value
        }

        /// Returns `value`.
        pub const fn view_ref_mut<'a, $($g)*>(&self, value: &'a mut $boxed) -> &'a mut $boxed {
          value
        }
      }
    };
  }

  #[cfg(not(feature = "allocator_api"))]
  impl_box_mut_viewer!([T: ?Sized] Box<T>);
  #[cfg(feature = "allocator_api")]
  impl_box_mut_viewer!([T: ?Sized, A: core::alloc::Allocator] Box<T, A>);

  /// The viewer of `Option<String>`: the view is `Option<&'a str>`.
  ///
  /// `view` returns `Option<&'a str>` and `view_ref` returns `Option<&'a String>`.
  #[derive(Clone, Copy, Debug, Default)]
  pub struct OptionStrViewer;

  #[allow(clippy::manual_map)]
  impl OptionStrViewer {
    /// Returns the string slice inside the `Option`, if any.
    pub const fn view<'a>(&self, value: &'a Option<String>) -> Option<&'a str> {
      match value {
        Some(string) => Some(string.as_str()),
        None => None,
      }
    }

    /// Returns the value as an `Option` of a reference.
    pub const fn view_ref<'a>(&self, value: &'a Option<String>) -> Option<&'a String> {
      value.as_ref()
    }
  }

  /// The mutable viewer of `Option<String>`: the mutable view is `Option<&'a mut str>`.
  ///
  /// `view_mut` returns `Option<&'a mut str>` and `view_ref_mut` returns `Option<&'a mut String>`.
  #[derive(Clone, Copy, Debug, Default)]
  pub struct OptionStrMutViewer;

  #[allow(clippy::manual_map)]
  impl OptionStrMutViewer {
    /// Returns the mutable string slice inside the `Option`, if any.
    pub const fn view_mut<'a>(&self, value: &'a mut Option<String>) -> Option<&'a mut str> {
      match value {
        Some(string) => Some(string.as_mut_str()),
        None => None,
      }
    }

    /// Returns the value as an `Option` of a mutable reference.
    pub const fn view_ref_mut<'a>(&self, value: &'a mut Option<String>) -> Option<&'a mut String> {
      value.as_mut()
    }
  }

  /// The viewer of `Option<Vec<T>>` (or `Option<Vec<T, A>>` with feature `allocator_api`): the
  /// view is `Option<&'a [T]>`.
  ///
  /// `view` returns `Option<&'a [T]>` and `view_ref` returns `Option<&'a Vec<T>>` (or
  /// `Option<&'a Vec<T, A>>`).
  #[derive(Clone, Copy, Debug, Default)]
  pub struct OptionSliceViewer;

  macro_rules! impl_option_slice_viewer {
    ([$($g:tt)*] $vec:ty) => {
      #[allow(clippy::manual_map)]
      impl OptionSliceViewer {
        /// Returns the slice inside the `Option`, if any.
        pub const fn view<'a, $($g)*>(&self, value: &'a Option<$vec>) -> Option<&'a [T]> {
          match value {
            Some(vec) => Some(vec.as_slice()),
            None => None,
          }
        }

        /// Returns the value as an `Option` of a reference.
        pub const fn view_ref<'a, $($g)*>(&self, value: &'a Option<$vec>) -> Option<&'a $vec> {
          value.as_ref()
        }
      }
    };
  }

  #[cfg(not(feature = "allocator_api"))]
  impl_option_slice_viewer!([T] Vec<T>);
  #[cfg(feature = "allocator_api")]
  impl_option_slice_viewer!([T, A: core::alloc::Allocator] Vec<T, A>);

  /// The mutable viewer of `Option<Vec<T>>` (or `Option<Vec<T, A>>` with feature `allocator_api`):
  /// the mutable view is `Option<&'a mut [T]>`.
  ///
  /// `view_mut` returns `Option<&'a mut [T]>` and `view_ref_mut` returns `Option<&'a mut Vec<T>>`
  /// (or `Option<&'a mut Vec<T, A>>`).
  #[derive(Clone, Copy, Debug, Default)]
  pub struct OptionSliceMutViewer;

  macro_rules! impl_option_slice_mut_viewer {
    ([$($g:tt)*] $vec:ty) => {
      #[allow(clippy::manual_map)]
      impl OptionSliceMutViewer {
        /// Returns the mutable slice inside the `Option`, if any.
        pub const fn view_mut<'a, $($g)*>(&self, value: &'a mut Option<$vec>) -> Option<&'a mut [T]> {
          match value {
            Some(vec) => Some(vec.as_mut_slice()),
            None => None,
          }
        }

        /// Returns the value as an `Option` of a mutable reference.
        pub const fn view_ref_mut<'a, $($g)*>(
          &self,
          value: &'a mut Option<$vec>,
        ) -> Option<&'a mut $vec> {
          value.as_mut()
        }
      }
    };
  }

  #[cfg(not(feature = "allocator_api"))]
  impl_option_slice_mut_viewer!([T] Vec<T>);
  #[cfg(feature = "allocator_api")]
  impl_option_slice_mut_viewer!([T, A: core::alloc::Allocator] Vec<T, A>);

  /// The viewer of `Option<Box<T>>` (or `Option<Box<T, A>>` with feature `allocator_api`): the
  /// view is `Option<&'a T>`.
  ///
  /// `view` returns `Option<&'a T>` and `view_ref` returns `Option<&'a Box<T>>` (or
  /// `Option<&'a Box<T, A>>`).
  #[derive(Clone, Copy, Debug, Default)]
  pub struct OptionBoxViewer;

  macro_rules! impl_option_box_viewer {
    ([$($g:tt)*] $boxed:ty) => {
      #[allow(
        clippy::borrowed_box,
        clippy::manual_map,
        clippy::explicit_auto_deref,
        clippy::borrow_deref_ref
      )]
      impl OptionBoxViewer {
        /// Returns the value inside the box inside the `Option`, if any.
        pub const fn view<'a, $($g)*>(&self, value: &'a Option<$boxed>) -> Option<&'a T> {
          match value {
            Some(boxed) => Some(&**boxed),
            None => None,
          }
        }

        /// Returns the value as an `Option` of a reference.
        pub const fn view_ref<'a, $($g)*>(&self, value: &'a Option<$boxed>) -> Option<&'a $boxed> {
          value.as_ref()
        }
      }
    };
  }

  #[cfg(not(feature = "allocator_api"))]
  impl_option_box_viewer!([T: ?Sized] Box<T>);
  #[cfg(feature = "allocator_api")]
  impl_option_box_viewer!([T: ?Sized, A: core::alloc::Allocator] Box<T, A>);

  /// The mutable viewer of `Option<Box<T>>` (or `Option<Box<T, A>>` with feature `allocator_api`):
  /// the mutable view is `Option<&'a mut T>`.
  ///
  /// `view_mut` returns `Option<&'a mut T>` and `view_ref_mut` returns `Option<&'a mut Box<T>>`
  /// (or `Option<&'a mut Box<T, A>>`).
  #[derive(Clone, Copy, Debug, Default)]
  pub struct OptionBoxMutViewer;

  macro_rules! impl_option_box_mut_viewer {
    ([$($g:tt)*] $boxed:ty) => {
      #[allow(
        clippy::manual_map,
        clippy::explicit_auto_deref,
        clippy::borrow_deref_ref
      )]
      impl OptionBoxMutViewer {
        /// Returns the value inside the box inside the `Option`, if any.
        pub const fn view_mut<'a, $($g)*>(
          &self,
          value: &'a mut Option<$boxed>,
        ) -> Option<&'a mut T> {
          match value {
            Some(boxed) => Some(&mut **boxed),
            None => None,
          }
        }

        /// Returns the value as an `Option` of a mutable reference.
        pub const fn view_ref_mut<'a, $($g)*>(
          &self,
          value: &'a mut Option<$boxed>,
        ) -> Option<&'a mut $boxed> {
          value.as_mut()
        }
      }
    };
  }

  #[cfg(not(feature = "allocator_api"))]
  impl_option_box_mut_viewer!([T: ?Sized] Box<T>);
  #[cfg(feature = "allocator_api")]
  impl_option_box_mut_viewer!([T: ?Sized, A: core::alloc::Allocator] Box<T, A>);
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use heap::{
  BoxMutViewer, BoxViewer, OptionBoxMutViewer, OptionBoxViewer, OptionSliceMutViewer,
  OptionSliceViewer, OptionStrMutViewer, OptionStrViewer, SliceMutViewer, SliceViewer,
  StrMutViewer, StrViewer,
};
