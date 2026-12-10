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
///     view(v) -> ViewType { expression }
///     view_ref(r) -> RefType { expression }
///     view_mut(m) -> ViewMutType { expression }
///     view_ref_mut(rm) -> RefMutType { expression }
///   }
/// }
/// ```
///
/// - The generics go in the brackets exactly as they would go between `impl<` and `>`, bounds and
///   const parameters included, and the brackets stay when they are empty. The `where [..]` part
///   is optional.
/// - Each line names the value (`v`, `r`, `m`, `rm`) the expression reads, which is `&Type` or
///   `&mut Type`, and gives the type of the result. Write `'a` for the lifetime of the borrow: the
///   result of `view` is `View<'a, Type>`, and so on for the other three.
/// - An expression is one expression, and a block if it needs statements. It appears in a `const fn`
///   too, so it must be evaluable in a constant, unless the first word below says otherwise.
///
/// The first word selects what is written, and may be left out:
///
/// - none: all four traits, the viewers, and the `Option` traits. Every role is available in a
///   `const fn`.
/// - `const_read`: `Viewable`, `ViewableMut`, `ConstViewable` and `ConstOptionViewable`. Only the
///   read roles are available in a `const fn`, and the mutable roles may use code that is not
///   `const`, such as a `DerefMut` impl.
/// - `const_mut`: `Viewable`, `ViewableMut`, `ConstViewableMut` and `ConstOptionViewableMut`. Only
///   the mutable roles are available in a `const fn`, and the read roles may use code that is not
///   `const`, such as a `Deref` impl.
/// - `runtime`: `Viewable` and `ViewableMut` only, and every expression may use any code.
///
/// `Type` must be `Sized` unless the first word is `runtime`, since the `Option` impls name
/// `Option<Type>`. The `Option` views apply the expression of each role to the value inside, and
/// the two storage roles are `Option<&Type>` and `Option<&mut Type>`, as for every `Option`.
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
    #[allow(dead_code, unreachable_pub, single_use_lifetimes, clippy::manual_map)]
    const _: () = {
      $crate::viewable!(@runtime impl $($input)*);
      $crate::viewable!(@viewer impl $($input)*);
      $crate::viewable!(@viewer_mut impl $($input)*);
    };
  };
  (const_read impl $($input:tt)*) => {
    #[allow(dead_code, unreachable_pub, single_use_lifetimes, clippy::manual_map)]
    const _: () = {
      $crate::viewable!(@runtime impl $($input)*);
      $crate::viewable!(@viewer impl $($input)*);
    };
  };
  (const_mut impl $($input:tt)*) => {
    #[allow(dead_code, unreachable_pub, single_use_lifetimes, clippy::manual_map)]
    const _: () = {
      $crate::viewable!(@runtime impl $($input)*);
      $crate::viewable!(@viewer_mut impl $($input)*);
    };
  };
  (runtime impl $($input:tt)*) => {
    #[allow(dead_code, unreachable_pub, single_use_lifetimes, clippy::manual_map)]
    const _: () = {
      $crate::viewable!(@runtime impl $($input)*);
    };
  };
  (
    @runtime impl [$($g:tt)*] $ty:ty $(where [$($w:tt)*])? {
      view($v:ident) -> $view:ty { $view_body:expr }
      view_ref($r:ident) -> $rf:ty { $ref_body:expr }
      view_mut($m:ident) -> $view_mut:ty { $mut_body:expr }
      view_ref_mut($rm:ident) -> $rf_mut:ty { $ref_mut_body:expr }
    }
  ) => {
    impl<$($g)*> $crate::Viewable for $ty $(where $($w)*)? {
      type View<'a> = $view where Self: 'a;
      type Ref<'a> = $rf where Self: 'a;

      fn view(&self) -> <Self as $crate::Viewable>::View<'_> {
        let $v = self;
        $view_body
      }

      fn view_ref(&self) -> <Self as $crate::Viewable>::Ref<'_> {
        let $r = self;
        $ref_body
      }
    }

    impl<$($g)*> $crate::ViewableMut for $ty $(where $($w)*)? {
      type ViewMut<'a> = $view_mut where Self: 'a;
      type RefMut<'a> = $rf_mut where Self: 'a;

      fn view_mut(&mut self) -> <Self as $crate::ViewableMut>::ViewMut<'_> {
        let $m = self;
        $mut_body
      }

      fn view_ref_mut(&mut self) -> <Self as $crate::ViewableMut>::RefMut<'_> {
        let $rm = self;
        $ref_mut_body
      }
    }
  };
  (
    @viewer impl [$($g:tt)*] $ty:ty $(where [$($w:tt)*])? {
      view($v:ident) -> $view:ty { $view_body:expr }
      view_ref($r:ident) -> $rf:ty { $ref_body:expr }
      view_mut($m:ident) -> $view_mut:ty { $mut_body:expr }
      view_ref_mut($rm:ident) -> $rf_mut:ty { $ref_mut_body:expr }
    }
  ) => {
    pub struct __Viewer<__T: ?Sized>($crate::__PhantomData<fn(&__T)>);

    impl<$($g)*> __Viewer<$ty> $(where $($w)*)? {
      pub const fn view<'a>(&self, $v: &'a $ty) -> <$ty as $crate::Viewable>::View<'a> {
        $view_body
      }

      pub const fn view_ref<'a>(&self, $r: &'a $ty) -> <$ty as $crate::Viewable>::Ref<'a> {
        $ref_body
      }
    }

    impl<$($g)*> $crate::ConstViewable for $ty $(where $($w)*)? {
      type Viewer = __Viewer<$ty>;

      const VIEWER: __Viewer<$ty> = __Viewer($crate::__PhantomData);
    }

    pub struct __OptionViewer<__T>($crate::__PhantomData<fn(&__T)>);

    impl<$($g)*> __OptionViewer<$ty> $(where $($w)*)? {
      pub const fn view<'a>(
        &self,
        value: &'a ::core::option::Option<$ty>,
      ) -> <::core::option::Option<$ty> as $crate::Viewable>::View<'a> {
        match value {
          ::core::option::Option::Some($v) => ::core::option::Option::Some($view_body),
          ::core::option::Option::None => ::core::option::Option::None,
        }
      }

      pub const fn view_ref<'a>(
        &self,
        value: &'a ::core::option::Option<$ty>,
      ) -> <::core::option::Option<$ty> as $crate::Viewable>::Ref<'a> {
        ::core::option::Option::as_ref(value)
      }
    }

    impl<$($g)*> $crate::ConstOptionViewable for $ty $(where $($w)*)? {
      type OptionViewer = __OptionViewer<$ty>;

      const OPTION_VIEWER: __OptionViewer<$ty> = __OptionViewer($crate::__PhantomData);
    }
  };
  (
    @viewer_mut impl [$($g:tt)*] $ty:ty $(where [$($w:tt)*])? {
      view($v:ident) -> $view:ty { $view_body:expr }
      view_ref($r:ident) -> $rf:ty { $ref_body:expr }
      view_mut($m:ident) -> $view_mut:ty { $mut_body:expr }
      view_ref_mut($rm:ident) -> $rf_mut:ty { $ref_mut_body:expr }
    }
  ) => {
    pub struct __ViewerMut<__T: ?Sized>($crate::__PhantomData<fn(&__T)>);

    impl<$($g)*> __ViewerMut<$ty> $(where $($w)*)? {
      pub const fn view_mut<'a>(
        &self,
        $m: &'a mut $ty,
      ) -> <$ty as $crate::ViewableMut>::ViewMut<'a> {
        $mut_body
      }

      pub const fn view_ref_mut<'a>(
        &self,
        $rm: &'a mut $ty,
      ) -> <$ty as $crate::ViewableMut>::RefMut<'a> {
        $ref_mut_body
      }
    }

    impl<$($g)*> $crate::ConstViewableMut for $ty $(where $($w)*)? {
      type ViewerMut = __ViewerMut<$ty>;

      const VIEWER_MUT: __ViewerMut<$ty> = __ViewerMut($crate::__PhantomData);
    }

    pub struct __OptionViewerMut<__T>($crate::__PhantomData<fn(&__T)>);

    impl<$($g)*> __OptionViewerMut<$ty> $(where $($w)*)? {
      pub const fn view_mut<'a>(
        &self,
        value: &'a mut ::core::option::Option<$ty>,
      ) -> <::core::option::Option<$ty> as $crate::ViewableMut>::ViewMut<'a> {
        match value {
          ::core::option::Option::Some($m) => ::core::option::Option::Some($mut_body),
          ::core::option::Option::None => ::core::option::Option::None,
        }
      }

      pub const fn view_ref_mut<'a>(
        &self,
        value: &'a mut ::core::option::Option<$ty>,
      ) -> <::core::option::Option<$ty> as $crate::ViewableMut>::RefMut<'a> {
        ::core::option::Option::as_mut(value)
      }
    }

    impl<$($g)*> $crate::ConstOptionViewableMut for $ty $(where $($w)*)? {
      type OptionViewerMut = __OptionViewerMut<$ty>;

      const OPTION_VIEWER_MUT: __OptionViewerMut<$ty> = __OptionViewerMut($crate::__PhantomData);
    }
  };
  ($($input:tt)*) => {
    compile_error!(
      "`viewable!` expects `[const_read | const_mut | runtime] impl [<generics>] Type [where [<predicates>]] \
       { view(v) -> View { expr } view_ref(r) -> Ref { expr } view_mut(m) -> ViewMut { expr } \
       view_ref_mut(rm) -> RefMut { expr } }`"
    );
  };
}
