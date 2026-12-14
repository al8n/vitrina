//! The impls for the types of `core`: they need neither `alloc` nor `std`.

use core::{
  cell::{Cell, OnceCell, RefCell},
  cmp::Ordering,
  marker::PhantomData,
  net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6},
  num::{
    NonZeroI8, NonZeroI16, NonZeroI32, NonZeroI64, NonZeroI128, NonZeroIsize, NonZeroU8,
    NonZeroU16, NonZeroU32, NonZeroU64, NonZeroU128, NonZeroUsize,
  },
  time::Duration,
};

use crate::{
  BorrowViewer, ConstOptionViewable, ConstOptionViewableMut, ConstViewable, ConstViewableMut,
  OptionBorrowViewer, OptionRefMutViewer, ReborrowMutViewer, ReborrowViewer, RefMutViewer,
  Viewable, ViewableMut,
};

// Scalars, and the other `Copy` types whose view is a copy.
copy_types!(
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
  NonZeroI8,
  NonZeroI16,
  NonZeroI32,
  NonZeroI64,
  NonZeroI128,
  NonZeroIsize,
  NonZeroU8,
  NonZeroU16,
  NonZeroU32,
  NonZeroU64,
  NonZeroU128,
  NonZeroUsize,
  Duration,
  IpAddr,
  Ipv4Addr,
  Ipv6Addr,
  SocketAddr,
  SocketAddrV4,
  SocketAddrV6,
  Ordering,
);

copy_type!([T: ?Sized] PhantomData<T>);

// `str`, `[T]` and `[T; N]`: the view is a reference to the value itself. `str` and `[T]` are
// unsized, so `Option<str>` does not exist and they have no `Option` impls.
read_ref!([] str);
write_ref!([] str);
read_ref!([T][T]);
write_ref!([T][T]);
ref_type!([T, const N: usize] [T; N]);

// Tuples up to arity 12: the view is `&Self`. Only the last element may be unsized.
macro_rules! tuples {
  ($(($($head:ident),*; $tail:ident))+) => {
    $( ref_type!([$($head,)* $tail: ?Sized] ($($head,)* $tail,)); )+
  };
}

tuples! {
  (; A)
  (A; B)
  (A, B; C)
  (A, B, C; D)
  (A, B, C, D; E)
  (A, B, C, D, E; F)
  (A, B, C, D, E, F; G)
  (A, B, C, D, E, F, G; H)
  (A, B, C, D, E, F, G, H; I)
  (A, B, C, D, E, F, G, H, I; J)
  (A, B, C, D, E, F, G, H, I, J; K)
  (A, B, C, D, E, F, G, H, I, J, K; L)
}

// Cells: the view is `&Self`.
ref_types!([T: ?Sized] Cell<T>, [T: ?Sized] RefCell<T>, [T] OnceCell<T>);

// The atomics, each on the targets that have it. The paths are written out because an import
// would be unused on a target without the type.
#[cfg(target_has_atomic = "8")]
ref_types!(
  [] core::sync::atomic::AtomicBool,
  [] core::sync::atomic::AtomicI8,
  [] core::sync::atomic::AtomicU8,
);

#[cfg(target_has_atomic = "16")]
ref_types!([] core::sync::atomic::AtomicI16, [] core::sync::atomic::AtomicU16);

#[cfg(target_has_atomic = "32")]
ref_types!([] core::sync::atomic::AtomicI32, [] core::sync::atomic::AtomicU32);

#[cfg(target_has_atomic = "64")]
ref_types!([] core::sync::atomic::AtomicI64, [] core::sync::atomic::AtomicU64);

#[cfg(target_has_atomic = "ptr")]
ref_types!(
  [] core::sync::atomic::AtomicIsize,
  [] core::sync::atomic::AtomicUsize,
  [T] core::sync::atomic::AtomicPtr<T>,
);

// `&'b T`: the view is `&'b T`, the field's own lifetime and not the borrow of the struct that
// holds it, so a getter returns what a hand-written one would. The reference is `Copy`, so the
// view of `Option<&'b T>` is `Option<&'b T>` too.
impl<'b, T: ?Sized> Viewable for &'b T {
  type View<'a>
    = &'b T
  where
    Self: 'a;
  type Ref<'a>
    = &'a &'b T
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    *self
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self
  }
}

impl<'b, T: ?Sized> ViewableMut for &'b T {
  type ViewMut<'a>
    = &'a mut &'b T
  where
    Self: 'a;
  type RefMut<'a>
    = &'a mut &'b T
  where
    Self: 'a;

  fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
    self
  }

  fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
    self
  }
}

impl<T: ?Sized> ConstViewable for &'_ T {
  type Viewer = BorrowViewer;

  const VIEWER: BorrowViewer = BorrowViewer;
}

impl<'b, T: ?Sized> ConstViewableMut for &'b T {
  type ViewerMut = RefMutViewer<&'b T>;

  const VIEWER_MUT: RefMutViewer<&'b T> = RefMutViewer::new();
}

impl<T: ?Sized> ConstOptionViewable for &'_ T {
  type OptionViewer = OptionBorrowViewer;

  const OPTION_VIEWER: OptionBorrowViewer = OptionBorrowViewer;
}

impl<'b, T: ?Sized> ConstOptionViewableMut for &'b T {
  type OptionViewerMut = OptionRefMutViewer<&'b T>;

  const OPTION_VIEWER_MUT: OptionRefMutViewer<&'b T> = OptionRefMutViewer::new();
}

// `&'b mut T`: the view is a shared reborrow, and the mutable view a mutable one. There is no
// `Option` impl: a `const` view of `Option<&mut T>` is left to the runtime path.
impl<'b, T: ?Sized> Viewable for &'b mut T {
  type View<'a>
    = &'a T
  where
    Self: 'a;
  type Ref<'a>
    = &'a &'b mut T
  where
    Self: 'a;

  fn view(&self) -> <Self as Viewable>::View<'_> {
    self
  }

  fn view_ref(&self) -> <Self as Viewable>::Ref<'_> {
    self
  }
}

impl<'b, T: ?Sized> ViewableMut for &'b mut T {
  type ViewMut<'a>
    = &'a mut T
  where
    Self: 'a;
  type RefMut<'a>
    = &'a mut &'b mut T
  where
    Self: 'a;

  fn view_mut(&mut self) -> <Self as ViewableMut>::ViewMut<'_> {
    self
  }

  fn view_ref_mut(&mut self) -> <Self as ViewableMut>::RefMut<'_> {
    self
  }
}

impl<T: ?Sized> ConstViewable for &'_ mut T {
  type Viewer = ReborrowViewer;

  const VIEWER: ReborrowViewer = ReborrowViewer;
}

impl<T: ?Sized> ConstViewableMut for &'_ mut T {
  type ViewerMut = ReborrowMutViewer;

  const VIEWER_MUT: ReborrowMutViewer = ReborrowMutViewer;
}
