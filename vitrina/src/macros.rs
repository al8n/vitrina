//! The `viewable!` helper macro.

/// Writes the view impls of a type from one input: [`Viewable`](crate::Viewable),
/// [`ViewableMut`](crate::ViewableMut), the viewer types, and the const impls
/// [`ConstViewable`](crate::ConstViewable), [`ConstViewableMut`](crate::ConstViewableMut),
/// [`ConstOptionViewable`](crate::ConstOptionViewable) and
/// [`ConstOptionViewableMut`](crate::ConstOptionViewableMut).
///
/// A crate that implements views for its own types should use it, a newtype around a foreign type
/// included, so that the runtime path and the const path cannot disagree: each projection is
/// written once and the macro uses it in both. The two `Option` traits give `Option<Type>` a const
/// view built from the same projections, so a field of that type needs nothing more. They are
/// written for `Type` and so cannot be written again by hand.
///
/// # Input
///
/// ```text
/// viewable! {
///   impl [<generics>] Type where [<predicates>] {
///     view[<'x>](v) -> ViewType { expression }
///     view_ref[<'x>](r) -> RefType { expression }
///     view_mut[<'x>](m) -> ViewMutType { expression }
///     view_ref_mut[<'x>](rm) -> RefMutType { expression }
///   }
/// }
/// ```
///
/// - The generics go in the brackets exactly as they would go between `impl<` and `>`, bounds and
///   const parameters included, and the brackets stay when they are empty. The `where [..]` part
///   is optional.
/// - Each line names the value (`v`, `r`, `m`, `rm`) the expression reads, which is `&Type` or
///   `&mut Type`, and gives the type of the result. Write `'a` for the lifetime of the borrow, or
///   name another borrow lifetime as in `view<'x>(v) -> &'x [T]` when the impl itself declares `'a`.
/// - Each projection body is compiled once as a hidden free function (`__vitrina_view`,
///   `__vitrina_view_ref`, `__vitrina_view_mut`, `__vitrina_view_ref_mut`; `const fn` in the const
///   modes and plain `fn` in `runtime` mode) inside an anonymous constant that the trait impls and
///   viewers all call by path. Because it is a free function, `return` stays inside the projection
///   and `Self` is not in scope in a body (name `Type` there instead). The result type may say
///   `Self`, as the trait impl reads it: the function returns the trait's associated type, such as
///   `<Type as Viewable>::Ref<'a>`. A predicate may say `Self` too: the trait impls read it as the
///   type, and the hidden functions and the viewers get `Type` in its place. The `__vitrina_*`
///   identifier prefix is reserved by the crate.
///
/// The first word selects what is written, and may be left out:
///
/// - none: all four traits, the viewers, and the `Option` traits. Every role is available in a
///   `const fn`.
/// - `const_mut`: `Viewable`, `ViewableMut`, `ConstViewableMut` and `ConstOptionViewableMut`. Only
///   the mutable roles are available in a `const fn`, and the read roles may use code that is not
///   `const`, such as a `Deref` impl.
/// - `runtime`: `Viewable` and `ViewableMut` only, and every expression may use any code.
///
/// `Type` must be `Sized` unless the first word is `runtime`, since the `Option` impls name
/// `Option<Type>`. The `Option` views call the inner projection function and wrap its result in
/// `Some`, and the two storage roles are `Option<&Type>` and `Option<&mut Type>`, as for every
/// `Option`.
///
/// The viewer types sit inside an anonymous constant, so the caller names nothing. A generated
/// `const` getter reaches them through `<T as ConstViewable>::Viewer`.
///
/// # Example
///
/// ```
/// use vitrina::{ConstViewable, View};
///
/// pub struct Tagged {
///   label: &'static str,
/// }
///
/// vitrina::viewable! {
///   impl [] Tagged {
///     view(t) -> &'static str { t.label }
///     view_ref(t) -> &'a Tagged { t }
///     view_mut(t) -> &'a mut Tagged { t }
///     view_ref_mut(t) -> &'a mut Tagged { t }
///   }
/// }
///
/// const fn label(tagged: &Tagged) -> View<'_, Tagged> {
///   <<Tagged as ConstViewable>::Viewer>::view(&<Tagged as ConstViewable>::VIEWER, tagged)
/// }
///
/// assert_eq!(label(&Tagged { label: "x" }), "x");
/// ```
#[macro_export]
macro_rules! viewable {
  (impl $($input:tt)*) => {
    $crate::viewable!(@norm [const] impl $($input)*);
  };
  (const_mut impl $($input:tt)*) => {
    $crate::viewable!(@norm [const_mut] impl $($input)*);
  };
  (runtime impl $($input:tt)*) => {
    $crate::viewable!(@norm [runtime] impl $($input)*);
  };
  (
    @norm [$mode:ident] impl [$($g:tt)*] $ty:ty $(where [$($w:tt)*])? {
      $($roles:tt)*
    }
  ) => {
    $crate::viewable!(
      @subst [$ty] [[$mode] [$($g)*] [$ty] [$(where $($w)*)?] [$($roles)*]] [] []
      $(where $($w)*)?
    );
  };
  // The where-clause with the type in place of `Self`, for the hidden functions and the viewers,
  // where `Self` is not the type: one token at a time, a group through a frame on the stack.
  (@subst [$ty:ty] [$($k:tt)*] [] [$($acc:tt)*]) => {
    $crate::viewable!(@subst_done [$($k)*] [$($acc)*]);
  };
  (
    @subst [$ty:ty] [$($k:tt)*] [[$kind:ident [$($outer:tt)*] [$($rest:tt)*]] $($stack:tt)*]
    [$($acc:tt)*]
  ) => {
    $crate::viewable!(@subst_close $kind [$ty] [$($k)*] [$($stack)*] [$($outer)*] [$($acc)*] $($rest)*);
  };
  (@subst [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($acc:tt)*] Self :: $($rest:tt)*) => {
    $crate::viewable!(@subst [$ty] [$($k)*] [$($stack)*] [$($acc)* <$ty> ::] $($rest)*);
  };
  (@subst [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($acc:tt)*] Self $($rest:tt)*) => {
    $crate::viewable!(@subst [$ty] [$($k)*] [$($stack)*] [$($acc)* $ty] $($rest)*);
  };
  (@subst [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($acc:tt)*] ($($inner:tt)*) $($rest:tt)*) => {
    $crate::viewable!(
      @subst [$ty] [$($k)*] [[paren [$($acc)*] [$($rest)*]] $($stack)*] [] $($inner)*
    );
  };
  (@subst [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($acc:tt)*] [$($inner:tt)*] $($rest:tt)*) => {
    $crate::viewable!(
      @subst [$ty] [$($k)*] [[bracket [$($acc)*] [$($rest)*]] $($stack)*] [] $($inner)*
    );
  };
  (@subst [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($acc:tt)*] {$($inner:tt)*} $($rest:tt)*) => {
    $crate::viewable!(
      @subst [$ty] [$($k)*] [[brace [$($acc)*] [$($rest)*]] $($stack)*] [] $($inner)*
    );
  };
  (@subst [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($acc:tt)*] $t:tt $($rest:tt)*) => {
    $crate::viewable!(@subst [$ty] [$($k)*] [$($stack)*] [$($acc)* $t] $($rest)*);
  };
  (
    @subst_close paren [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($outer:tt)*] [$($inner:tt)*]
    $($rest:tt)*
  ) => {
    $crate::viewable!(@subst [$ty] [$($k)*] [$($stack)*] [$($outer)* ($($inner)*)] $($rest)*);
  };
  (
    @subst_close bracket [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($outer:tt)*] [$($inner:tt)*]
    $($rest:tt)*
  ) => {
    $crate::viewable!(@subst [$ty] [$($k)*] [$($stack)*] [$($outer)* [$($inner)*]] $($rest)*);
  };
  (
    @subst_close brace [$ty:ty] [$($k:tt)*] [$($stack:tt)*] [$($outer:tt)*] [$($inner:tt)*]
    $($rest:tt)*
  ) => {
    $crate::viewable!(@subst [$ty] [$($k)*] [$($stack)*] [$($outer)* {$($inner)*}] $($rest)*);
  };
  (
    @subst_done [[$mode:ident] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($roles:tt)*]]
    [$($ws:tt)*]
  ) => {
    $crate::viewable!(@pick_lt [$mode] [$($g)*] [$ty] [$($w)*] [$($ws)*] [] $($roles)*);
  };
  (
    @pick_lt [$mode:ident] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($ws:tt)*] [$($acc:tt)*]
    $role:ident <$lt:lifetime> ($p:ident) -> $ret:ty { $($body:tt)* }
    $($rest:tt)*
  ) => {
    $crate::viewable!(
      @pick_lt [$mode] [$($g)*] [$ty] [$($w)*] [$($ws)*]
      [$($acc)* $role <$lt> ($p) -> $ret { $($body)* }]
      $($rest)*
    );
  };
  (
    @pick_lt [$mode:ident] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($ws:tt)*] [$($acc:tt)*]
    $role:ident ($p:ident) -> $ret:ty { $($body:tt)* }
    $($rest:tt)*
  ) => {
    $crate::viewable!(
      @pick_lt [$mode] [$($g)*] [$ty] [$($w)*] [$($ws)*]
      [$($acc)* $role <'a> ($p) -> $ret { $($body)* }]
      $($rest)*
    );
  };
  (
    @pick_lt [const] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($ws:tt)*] [
      view <$v_lt:lifetime> ($v:ident) -> $view:ty { $($view_body:tt)* }
      view_ref <$r_lt:lifetime> ($r:ident) -> $rf:ty { $($ref_body:tt)* }
      view_mut <$m_lt:lifetime> ($m:ident) -> $view_mut:ty { $($mut_body:tt)* }
      view_ref_mut <$rm_lt:lifetime> ($rm:ident) -> $rf_mut:ty { $($ref_mut_body:tt)* }
    ]
  ) => {
    #[allow(
      dead_code,
      unreachable_pub,
      single_use_lifetimes,
      clippy::manual_map,
      clippy::needless_lifetimes,
      clippy::ptr_arg
    )]
    const _: () = {
      #[inline]
      const fn __vitrina_view<$v_lt, $($g)*>(
        $v: &$v_lt $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::Viewable>::View<$v_lt> $($ws)* {
        $($view_body)*
      }

      #[inline]
      const fn __vitrina_view_ref<$r_lt, $($g)*>(
        $r: &$r_lt $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::Viewable>::Ref<$r_lt> $($ws)* {
        $($ref_body)*
      }

      #[inline]
      const fn __vitrina_view_mut<$m_lt, $($g)*>(
        $m: &$m_lt mut $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::ViewableMut>::ViewMut<$m_lt> $($ws)* {
        $($mut_body)*
      }

      #[inline]
      const fn __vitrina_view_ref_mut<$rm_lt, $($g)*>(
        $rm: &$rm_lt mut $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::ViewableMut>::RefMut<$rm_lt> $($ws)* {
        $($ref_mut_body)*
      }

      $crate::viewable!(
        @runtime [$($g)*] [$ty] [$($w)*]
        view <$v_lt> -> $view;
        view_ref <$r_lt> -> $rf;
        view_mut <$m_lt> -> $view_mut;
        view_ref_mut <$rm_lt> -> $rf_mut;
      );

      pub mod __vitrina_viewers {
        pub struct Viewer<__T: ?::core::marker::Sized> {
          _marker: $crate::__PhantomData<fn(&__T)>,
        }

        impl<__T: ?::core::marker::Sized> Viewer<__T> {
          pub const NEW: Self = Self {
            _marker: $crate::__PhantomData,
          };
        }

        impl<__T: ?::core::marker::Sized> ::core::clone::Clone for Viewer<__T> {
          fn clone(&self) -> Self {
            *self
          }
        }

        impl<__T: ?::core::marker::Sized> ::core::marker::Copy for Viewer<__T> {}

        pub struct OptionViewer<__T: ?::core::marker::Sized> {
          _marker: $crate::__PhantomData<fn(&__T)>,
        }

        impl<__T: ?::core::marker::Sized> OptionViewer<__T> {
          pub const NEW: Self = Self {
            _marker: $crate::__PhantomData,
          };
        }

        impl<__T: ?::core::marker::Sized> ::core::clone::Clone for OptionViewer<__T> {
          fn clone(&self) -> Self {
            *self
          }
        }

        impl<__T: ?::core::marker::Sized> ::core::marker::Copy for OptionViewer<__T> {}

        pub struct ViewerMut<__T: ?::core::marker::Sized> {
          _marker: $crate::__PhantomData<fn(&__T)>,
        }

        impl<__T: ?::core::marker::Sized> ViewerMut<__T> {
          pub const NEW: Self = Self {
            _marker: $crate::__PhantomData,
          };
        }

        impl<__T: ?::core::marker::Sized> ::core::clone::Clone for ViewerMut<__T> {
          fn clone(&self) -> Self {
            *self
          }
        }

        impl<__T: ?::core::marker::Sized> ::core::marker::Copy for ViewerMut<__T> {}

        pub struct OptionViewerMut<__T: ?::core::marker::Sized> {
          _marker: $crate::__PhantomData<fn(&__T)>,
        }

        impl<__T: ?::core::marker::Sized> OptionViewerMut<__T> {
          pub const NEW: Self = Self {
            _marker: $crate::__PhantomData,
          };
        }

        impl<__T: ?::core::marker::Sized> ::core::clone::Clone for OptionViewerMut<__T> {
          fn clone(&self) -> Self {
            *self
          }
        }

        impl<__T: ?::core::marker::Sized> ::core::marker::Copy for OptionViewerMut<__T> {}
      }

      $crate::viewable!(@viewer [$($g)*] [$ty] [$($w)*] [$($ws)*] view <$v_lt>; view_ref <$r_lt>;);
      $crate::viewable!(@viewer_mut [$($g)*] [$ty] [$($w)*] [$($ws)*] view_mut <$m_lt>; view_ref_mut <$rm_lt>;);
    };
  };
  (
    @pick_lt [const_mut] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($ws:tt)*] [
      view <$v_lt:lifetime> ($v:ident) -> $view:ty { $($view_body:tt)* }
      view_ref <$r_lt:lifetime> ($r:ident) -> $rf:ty { $($ref_body:tt)* }
      view_mut <$m_lt:lifetime> ($m:ident) -> $view_mut:ty { $($mut_body:tt)* }
      view_ref_mut <$rm_lt:lifetime> ($rm:ident) -> $rf_mut:ty { $($ref_mut_body:tt)* }
    ]
  ) => {
    #[allow(
      dead_code,
      unreachable_pub,
      single_use_lifetimes,
      clippy::manual_map,
      clippy::needless_lifetimes,
      clippy::ptr_arg
    )]
    const _: () = {
      #[inline]
      fn __vitrina_view<$v_lt, $($g)*>(
        $v: &$v_lt $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::Viewable>::View<$v_lt> $($ws)* {
        $($view_body)*
      }

      #[inline]
      fn __vitrina_view_ref<$r_lt, $($g)*>(
        $r: &$r_lt $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::Viewable>::Ref<$r_lt> $($ws)* {
        $($ref_body)*
      }

      #[inline]
      const fn __vitrina_view_mut<$m_lt, $($g)*>(
        $m: &$m_lt mut $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::ViewableMut>::ViewMut<$m_lt> $($ws)* {
        $($mut_body)*
      }

      #[inline]
      const fn __vitrina_view_ref_mut<$rm_lt, $($g)*>(
        $rm: &$rm_lt mut $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::ViewableMut>::RefMut<$rm_lt> $($ws)* {
        $($ref_mut_body)*
      }

      $crate::viewable!(
        @runtime [$($g)*] [$ty] [$($w)*]
        view <$v_lt> -> $view;
        view_ref <$r_lt> -> $rf;
        view_mut <$m_lt> -> $view_mut;
        view_ref_mut <$rm_lt> -> $rf_mut;
      );

      pub mod __vitrina_viewers {
        pub struct ViewerMut<__T: ?::core::marker::Sized> {
          _marker: $crate::__PhantomData<fn(&__T)>,
        }

        impl<__T: ?::core::marker::Sized> ViewerMut<__T> {
          pub const NEW: Self = Self {
            _marker: $crate::__PhantomData,
          };
        }

        impl<__T: ?::core::marker::Sized> ::core::clone::Clone for ViewerMut<__T> {
          fn clone(&self) -> Self {
            *self
          }
        }

        impl<__T: ?::core::marker::Sized> ::core::marker::Copy for ViewerMut<__T> {}

        pub struct OptionViewerMut<__T: ?::core::marker::Sized> {
          _marker: $crate::__PhantomData<fn(&__T)>,
        }

        impl<__T: ?::core::marker::Sized> OptionViewerMut<__T> {
          pub const NEW: Self = Self {
            _marker: $crate::__PhantomData,
          };
        }

        impl<__T: ?::core::marker::Sized> ::core::clone::Clone for OptionViewerMut<__T> {
          fn clone(&self) -> Self {
            *self
          }
        }

        impl<__T: ?::core::marker::Sized> ::core::marker::Copy for OptionViewerMut<__T> {}
      }

      $crate::viewable!(@viewer_mut [$($g)*] [$ty] [$($w)*] [$($ws)*] view_mut <$m_lt>; view_ref_mut <$rm_lt>;);
    };
  };
  (
    @pick_lt [runtime] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($ws:tt)*] [
      view <$v_lt:lifetime> ($v:ident) -> $view:ty { $($view_body:tt)* }
      view_ref <$r_lt:lifetime> ($r:ident) -> $rf:ty { $($ref_body:tt)* }
      view_mut <$m_lt:lifetime> ($m:ident) -> $view_mut:ty { $($mut_body:tt)* }
      view_ref_mut <$rm_lt:lifetime> ($rm:ident) -> $rf_mut:ty { $($ref_mut_body:tt)* }
    ]
  ) => {
    #[allow(
      dead_code,
      unreachable_pub,
      single_use_lifetimes,
      clippy::manual_map,
      clippy::needless_lifetimes,
      clippy::ptr_arg
    )]
    const _: () = {
      #[inline]
      fn __vitrina_view<$v_lt, $($g)*>(
        $v: &$v_lt $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::Viewable>::View<$v_lt> $($ws)* {
        $($view_body)*
      }

      #[inline]
      fn __vitrina_view_ref<$r_lt, $($g)*>(
        $r: &$r_lt $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::Viewable>::Ref<$r_lt> $($ws)* {
        $($ref_body)*
      }

      #[inline]
      fn __vitrina_view_mut<$m_lt, $($g)*>(
        $m: &$m_lt mut $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::ViewableMut>::ViewMut<$m_lt> $($ws)* {
        $($mut_body)*
      }

      #[inline]
      fn __vitrina_view_ref_mut<$rm_lt, $($g)*>(
        $rm: &$rm_lt mut $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::ViewableMut>::RefMut<$rm_lt> $($ws)* {
        $($ref_mut_body)*
      }

      $crate::viewable!(
        @runtime [$($g)*] [$ty] [$($w)*]
        view <$v_lt> -> $view;
        view_ref <$r_lt> -> $rf;
        view_mut <$m_lt> -> $view_mut;
        view_ref_mut <$rm_lt> -> $rf_mut;
      );
    };
  };
  (
    @runtime [$($g:tt)*] [$ty:ty] [$($w:tt)*]
    view <$v_lt:lifetime> -> $view:ty;
    view_ref <$r_lt:lifetime> -> $rf:ty;
    view_mut <$m_lt:lifetime> -> $view_mut:ty;
    view_ref_mut <$rm_lt:lifetime> -> $rf_mut:ty;
  ) => {
    impl<$($g)*> $crate::Viewable for $ty $($w)* {
      type View<$v_lt> = $view where Self: $v_lt;
      type Ref<$r_lt> = $rf where Self: $r_lt;

      #[inline]
      fn view(&self) -> <Self as $crate::Viewable>::View<'_> {
        __vitrina_view(self)
      }

      #[inline]
      fn view_ref(&self) -> <Self as $crate::Viewable>::Ref<'_> {
        __vitrina_view_ref(self)
      }
    }

    impl<$($g)*> $crate::ViewableMut for $ty $($w)* {
      type ViewMut<$m_lt> = $view_mut where Self: $m_lt;
      type RefMut<$rm_lt> = $rf_mut where Self: $rm_lt;

      #[inline]
      fn view_mut(&mut self) -> <Self as $crate::ViewableMut>::ViewMut<'_> {
        __vitrina_view_mut(self)
      }

      #[inline]
      fn view_ref_mut(&mut self) -> <Self as $crate::ViewableMut>::RefMut<'_> {
        __vitrina_view_ref_mut(self)
      }
    }
  };
  (
    @viewer [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($ws:tt)*]
    view <$v_lt:lifetime>;
    view_ref <$r_lt:lifetime>;
  ) => {
    impl<$($g)*> __vitrina_viewers::Viewer<$ty> $($ws)* {
      #[inline]
      pub const fn view<$v_lt>(
        &self,
        __vitrina_value: &$v_lt $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::Viewable>::View<$v_lt> {
        __vitrina_view(__vitrina_value)
      }

      #[inline]
      pub const fn view_ref<$r_lt>(
        &self,
        __vitrina_value: &$r_lt $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::Viewable>::Ref<$r_lt> {
        __vitrina_view_ref(__vitrina_value)
      }
    }

    impl<$($g)*> $crate::ConstViewable for $ty $($w)* {
      type Viewer = __vitrina_viewers::Viewer<$ty>;

      const VIEWER: __vitrina_viewers::Viewer<$ty> = __vitrina_viewers::Viewer::NEW;
    }

    impl<$($g)*> __vitrina_viewers::OptionViewer<$ty> $($ws)* {
      #[inline]
      #[allow(clippy::unnecessary_unwrap)]
      pub const fn view<$v_lt>(
        &self,
        __vitrina_value: &$v_lt ::core::option::Option<$ty>,
      ) -> <::core::option::Option<$ty> as $crate::Viewable>::View<$v_lt> {
        if ::core::option::Option::is_some(__vitrina_value) {
          ::core::option::Option::Some(__vitrina_view(::core::option::Option::unwrap(
            ::core::option::Option::as_ref(__vitrina_value),
          )))
        } else {
          ::core::option::Option::None
        }
      }

      #[inline]
      pub const fn view_ref<$r_lt>(
        &self,
        __vitrina_value: &$r_lt ::core::option::Option<$ty>,
      ) -> <::core::option::Option<$ty> as $crate::Viewable>::Ref<$r_lt> {
        ::core::option::Option::as_ref(__vitrina_value)
      }
    }

    impl<$($g)*> $crate::ConstOptionViewable for $ty $($w)* {
      type OptionViewer = __vitrina_viewers::OptionViewer<$ty>;

      const OPTION_VIEWER: __vitrina_viewers::OptionViewer<$ty> =
        __vitrina_viewers::OptionViewer::NEW;
    }
  };
  (
    @viewer_mut [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($ws:tt)*]
    view_mut <$m_lt:lifetime>;
    view_ref_mut <$rm_lt:lifetime>;
  ) => {
    impl<$($g)*> __vitrina_viewers::ViewerMut<$ty> $($ws)* {
      #[inline]
      pub const fn view_mut<$m_lt>(
        &self,
        __vitrina_value: &$m_lt mut $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::ViewableMut>::ViewMut<$m_lt> {
        __vitrina_view_mut(__vitrina_value)
      }

      #[inline]
      pub const fn view_ref_mut<$rm_lt>(
        &self,
        __vitrina_value: &$rm_lt mut $crate::__private::Identity<$ty>,
      ) -> <$ty as $crate::ViewableMut>::RefMut<$rm_lt> {
        __vitrina_view_ref_mut(__vitrina_value)
      }
    }

    impl<$($g)*> $crate::ConstViewableMut for $ty $($w)* {
      type ViewerMut = __vitrina_viewers::ViewerMut<$ty>;

      const VIEWER_MUT: __vitrina_viewers::ViewerMut<$ty> = __vitrina_viewers::ViewerMut::NEW;
    }

    impl<$($g)*> __vitrina_viewers::OptionViewerMut<$ty> $($ws)* {
      #[inline]
      #[allow(clippy::unnecessary_unwrap)]
      pub const fn view_mut<$m_lt>(
        &self,
        __vitrina_value: &$m_lt mut ::core::option::Option<$ty>,
      ) -> <::core::option::Option<$ty> as $crate::ViewableMut>::ViewMut<$m_lt> {
        if ::core::option::Option::is_some(__vitrina_value) {
          ::core::option::Option::Some(__vitrina_view_mut(::core::option::Option::unwrap(
            ::core::option::Option::as_mut(__vitrina_value),
          )))
        } else {
          ::core::option::Option::None
        }
      }

      #[inline]
      pub const fn view_ref_mut<$rm_lt>(
        &self,
        __vitrina_value: &$rm_lt mut ::core::option::Option<$ty>,
      ) -> <::core::option::Option<$ty> as $crate::ViewableMut>::RefMut<$rm_lt> {
        ::core::option::Option::as_mut(__vitrina_value)
      }
    }

    impl<$($g)*> $crate::ConstOptionViewableMut for $ty $($w)* {
      type OptionViewerMut = __vitrina_viewers::OptionViewerMut<$ty>;

      const OPTION_VIEWER_MUT: __vitrina_viewers::OptionViewerMut<$ty> =
        __vitrina_viewers::OptionViewerMut::NEW;
    }
  };
  ($($input:tt)*) => {
    ::core::compile_error!(
      "`viewable!` expects `[const_mut | runtime] impl [<generics>] Type [where [<predicates>]] \
       { view[<'x>](v) -> View { expr } view_ref[<'x>](r) -> Ref { expr } \
       view_mut[<'x>](m) -> ViewMut { expr } view_ref_mut[<'x>](rm) -> RefMut { expr } }`"
    );
  };
}
