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
///   is optional. The type may not hold `'_`: the hidden functions repeat it in their signatures,
///   where rustc cannot tell which lifetime it means (E0106), so declare and name the lifetime,
///   `impl ['s] Label<'s>`.
/// - Each line names the value (`v`, `r`, `m`, `rm`) the expression reads, which is `&Type` or
///   `&mut Type`, and gives the type of the result. When the result or body names the borrow
///   lifetime, declare it on that role, as in `view<'x>(v) -> &'x [T]`. A role that returns an
///   owned value or a value borrowed for a lifetime of the type can omit the role lifetime.
/// - Each projection body is compiled once as a hidden free function (`__vitrina_view`,
///   `__vitrina_view_ref`, `__vitrina_view_mut`, `__vitrina_view_ref_mut`; `const fn` in the const
///   modes and plain `fn` in `runtime` mode) inside an anonymous constant that the trait impls and
///   viewers all call by path. Because it is a free function, `return` stays inside the projection
///   and `Self` is not in scope in a body (name `Type` there instead). The result type may say
///   `Self`, as the trait impl reads it: the function returns the trait's associated type, such as
///   `<Type as Viewable>::Ref<'a>`. The generics and the predicates may not say `Self`: the hidden
///   functions declare them as written, and rustc refuses `Self` there (E0411), so name `Type`.
///   The `__vitrina_*` identifier prefix is reserved by the crate.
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
///     view_ref<'a>(t) -> &'a Tagged { t }
///     view_mut<'a>(t) -> &'a mut Tagged { t }
///     view_ref_mut<'a>(t) -> &'a mut Tagged { t }
///   }
/// }
///
/// const fn label(tagged: &Tagged) -> View<'_, Tagged> {
///   <<Tagged as ConstViewable>::Viewer>::view(&<Tagged as ConstViewable>::VIEWER, tagged)
/// }
///
/// assert_eq!(label(&Tagged { label: "x" }), "x");
/// ```
///
/// A projection can return a reference stored by the type, independently of the borrow of the
/// projection input. Here `view` returns the stored lifetime and the other roles name their own.
///
/// ```
/// use vitrina::Viewable;
///
/// struct Label<'a>(&'a str);
///
/// vitrina::viewable! {
///   impl ['a] Label<'a> {
///     view(label) -> &'a str { label.0 }
///     view_ref<'x>(label) -> &'x Self { label }
///     view_mut<'x>(label) -> &'x mut &'a str { &mut label.0 }
///     view_ref_mut<'x>(label) -> &'x mut Self { label }
///   }
/// }
///
/// let text = String::from("label");
/// let view = { let label = Label(&text); label.view() };
/// assert_eq!(view, "label");
/// ```
///
/// A borrow lifetime in a result must be declared on that role:
///
/// ```compile_fail,E0261
/// pub struct Number(u8);
///
/// vitrina::viewable! {
///   runtime impl [] Number {
///     view(v) -> &'a u8 { &v.0 }
///     view_ref<'x>(v) -> &'x Number { v }
///     view_mut<'x>(v) -> &'x mut u8 { &mut v.0 }
///     view_ref_mut<'x>(v) -> &'x mut Number { v }
///   }
/// }
/// ```
///
/// An anonymous lifetime in the type does not compile:
///
/// ```compile_fail,E0106
/// pub struct Label<'s>(&'s str);
///
/// vitrina::viewable! {
///   runtime impl [] Label<'_> {
///     view<'a>(l) -> &'a str { l.0 }
///     view_ref<'a>(l) -> &'a str { l.0 }
///     view_mut<'a>(l) -> &'a str { l.0 }
///     view_ref_mut<'a>(l) -> &'a str { l.0 }
///   }
/// }
/// ```
///
/// `Self` in a predicate, or in a bound of the generics, does not compile:
///
/// ```compile_fail,E0411
/// pub struct Tagged {
///   label: &'static str,
/// }
///
/// vitrina::viewable! {
///   impl [] Tagged where [Self: Sized] {
///     view(t) -> &'static str { t.label }
///     view_ref<'a>(t) -> &'a Tagged { t }
///     view_mut<'a>(t) -> &'a mut Tagged { t }
///     view_ref_mut<'a>(t) -> &'a mut Tagged { t }
///   }
/// }
/// ```
#[macro_export]
macro_rules! viewable {
  (impl $($input:tt)*) => {
    $crate::viewable!(@norm [const] impl $($input)*);
  };
  (const_mut impl $($input:tt)*) => {
    $crate::viewable!(@norm [const_mut] impl $($input)*);
  };
  (r#const_mut impl $($input:tt)*) => {
    $crate::viewable!(@norm [const_mut] impl $($input)*);
  };
  (runtime impl $($input:tt)*) => {
    $crate::viewable!(@norm [runtime] impl $($input)*);
  };
  (r#runtime impl $($input:tt)*) => {
    $crate::viewable!(@norm [runtime] impl $($input)*);
  };
  (
    @norm [$mode:ident] impl [$($g:tt)*] $ty:ty $(where [$($w:tt)*])? {
      $($roles:tt)*
    }
  ) => {
    $crate::viewable!(@pick_lt [$mode] [$($g)*] [$ty] [$(where $($w)*)?] [] $($roles)*);
  };
  (@pick_lt $mode:tt $g:tt $ty:tt $w:tt $acc:tt r#view $($tail:tt)*) => {
    $crate::viewable!(@pick_lt $mode $g $ty $w $acc view $($tail)*);
  };
  (@pick_lt $mode:tt $g:tt $ty:tt $w:tt $acc:tt r#view_ref $($tail:tt)*) => {
    $crate::viewable!(@pick_lt $mode $g $ty $w $acc view_ref $($tail)*);
  };
  (@pick_lt $mode:tt $g:tt $ty:tt $w:tt $acc:tt r#view_mut $($tail:tt)*) => {
    $crate::viewable!(@pick_lt $mode $g $ty $w $acc view_mut $($tail)*);
  };
  (@pick_lt $mode:tt $g:tt $ty:tt $w:tt $acc:tt r#view_ref_mut $($tail:tt)*) => {
    $crate::viewable!(@pick_lt $mode $g $ty $w $acc view_ref_mut $($tail)*);
  };
  (
    @pick_lt [$mode:ident] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($acc:tt)*]
    $role:ident <$lt:lifetime> ($p:ident) -> $ret:ty { $($body:tt)* }
    $($rest:tt)*
  ) => {
    $crate::viewable!(
      @pick_lt [$mode] [$($g)*] [$ty] [$($w)*]
      [$($acc)* $role <$lt> ($p) -> $ret { $($body)* }]
      $($rest)*
    );
  };
  (
    @pick_lt [$mode:ident] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [$($acc:tt)*]
    $role:ident ($p:ident) -> $ret:ty { $($body:tt)* }
    $($rest:tt)*
  ) => {
    $crate::viewable!(
      @pick_lt [$mode] [$($g)*] [$ty] [$($w)*]
      [$($acc)* $role <'__vitrina_lifetime0> ($p) -> $ret { $($body)* }]
      $($rest)*
    );
  };
  (
    @pick_lt [const] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [
      view <$v_lt:lifetime> ($v:ident) -> $view:ty { $($view_body:tt)* }
      view_ref <$r_lt:lifetime> ($r:ident) -> $rf:ty { $($ref_body:tt)* }
      view_mut <$m_lt:lifetime> ($m:ident) -> $view_mut:ty { $($mut_body:tt)* }
      view_ref_mut <$rm_lt:lifetime> ($rm:ident) -> $rf_mut:ty { $($ref_mut_body:tt)* }
    ]
  ) => {
    #[allow(
      clippy::manual_map,
      clippy::needless_lifetimes,
      clippy::ptr_arg
    )]
    const _: () = {
      macro_rules! __vitrina_target {
        () => { $ty };
      }

      #[inline]
      const fn __vitrina_view<$v_lt, $($g)*>(
        $v: &$v_lt $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::Viewable>::View<$v_lt> $($w)* {
        $($view_body)*
      }

      #[inline]
      const fn __vitrina_view_ref<$r_lt, $($g)*>(
        $r: &$r_lt $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::Viewable>::Ref<$r_lt> $($w)* {
        $($ref_body)*
      }

      #[inline]
      const fn __vitrina_view_mut<$m_lt, $($g)*>(
        $m: &$m_lt mut $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::ViewableMut>::ViewMut<$m_lt> $($w)* {
        $($mut_body)*
      }

      #[inline]
      const fn __vitrina_view_ref_mut<$rm_lt, $($g)*>(
        $rm: &$rm_lt mut $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::ViewableMut>::RefMut<$rm_lt> $($w)* {
        $($ref_mut_body)*
      }

      $crate::viewable!(
        @runtime [$($g)*] [$ty] [$($w)*]
        view <$v_lt> -> $view;
        view_ref <$r_lt> -> $rf;
        view_mut <$m_lt> -> $view_mut;
        view_ref_mut <$rm_lt> -> $rf_mut;
      );

      mod __vitrina_viewers {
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

      $crate::viewable!(@viewer [$($g)*] [$ty] [$($w)*] view <$v_lt>; view_ref <$r_lt>;);
      $crate::viewable!(@viewer_mut [$($g)*] [$ty] [$($w)*] view_mut <$m_lt>; view_ref_mut <$rm_lt>;);
    };
  };
  (
    @pick_lt [const_mut] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [
      view <$v_lt:lifetime> ($v:ident) -> $view:ty { $($view_body:tt)* }
      view_ref <$r_lt:lifetime> ($r:ident) -> $rf:ty { $($ref_body:tt)* }
      view_mut <$m_lt:lifetime> ($m:ident) -> $view_mut:ty { $($mut_body:tt)* }
      view_ref_mut <$rm_lt:lifetime> ($rm:ident) -> $rf_mut:ty { $($ref_mut_body:tt)* }
    ]
  ) => {
    #[allow(
      clippy::manual_map,
      clippy::needless_lifetimes,
      clippy::ptr_arg
    )]
    const _: () = {
      macro_rules! __vitrina_target {
        () => { $ty };
      }

      #[inline]
      fn __vitrina_view<$v_lt, $($g)*>(
        $v: &$v_lt $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::Viewable>::View<$v_lt> $($w)* {
        $($view_body)*
      }

      #[inline]
      fn __vitrina_view_ref<$r_lt, $($g)*>(
        $r: &$r_lt $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::Viewable>::Ref<$r_lt> $($w)* {
        $($ref_body)*
      }

      #[inline]
      const fn __vitrina_view_mut<$m_lt, $($g)*>(
        $m: &$m_lt mut $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::ViewableMut>::ViewMut<$m_lt> $($w)* {
        $($mut_body)*
      }

      #[inline]
      const fn __vitrina_view_ref_mut<$rm_lt, $($g)*>(
        $rm: &$rm_lt mut $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::ViewableMut>::RefMut<$rm_lt> $($w)* {
        $($ref_mut_body)*
      }

      $crate::viewable!(
        @runtime [$($g)*] [$ty] [$($w)*]
        view <$v_lt> -> $view;
        view_ref <$r_lt> -> $rf;
        view_mut <$m_lt> -> $view_mut;
        view_ref_mut <$rm_lt> -> $rf_mut;
      );

      mod __vitrina_viewers {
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

      $crate::viewable!(@viewer_mut [$($g)*] [$ty] [$($w)*] view_mut <$m_lt>; view_ref_mut <$rm_lt>;);
    };
  };
  (
    @pick_lt [runtime] [$($g:tt)*] [$ty:ty] [$($w:tt)*] [
      view <$v_lt:lifetime> ($v:ident) -> $view:ty { $($view_body:tt)* }
      view_ref <$r_lt:lifetime> ($r:ident) -> $rf:ty { $($ref_body:tt)* }
      view_mut <$m_lt:lifetime> ($m:ident) -> $view_mut:ty { $($mut_body:tt)* }
      view_ref_mut <$rm_lt:lifetime> ($rm:ident) -> $rf_mut:ty { $($ref_mut_body:tt)* }
    ]
  ) => {
    #[allow(
      clippy::manual_map,
      clippy::needless_lifetimes,
      clippy::ptr_arg
    )]
    const _: () = {
      macro_rules! __vitrina_target {
        () => { $ty };
      }

      #[inline]
      fn __vitrina_view<$v_lt, $($g)*>(
        $v: &$v_lt $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::Viewable>::View<$v_lt> $($w)* {
        $($view_body)*
      }

      #[inline]
      fn __vitrina_view_ref<$r_lt, $($g)*>(
        $r: &$r_lt $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::Viewable>::Ref<$r_lt> $($w)* {
        $($ref_body)*
      }

      #[inline]
      fn __vitrina_view_mut<$m_lt, $($g)*>(
        $m: &$m_lt mut $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::ViewableMut>::ViewMut<$m_lt> $($w)* {
        $($mut_body)*
      }

      #[inline]
      fn __vitrina_view_ref_mut<$rm_lt, $($g)*>(
        $rm: &$rm_lt mut $crate::__private::Identity<__vitrina_target!()>,
      ) -> <__vitrina_target!() as $crate::ViewableMut>::RefMut<$rm_lt> $($w)* {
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
      fn view(&self) -> <$ty as $crate::Viewable>::View<'_> {
        __vitrina_view(self)
      }

      #[inline]
      fn view_ref(&self) -> <$ty as $crate::Viewable>::Ref<'_> {
        __vitrina_view_ref(self)
      }
    }

    impl<$($g)*> $crate::ViewableMut for $ty $($w)* {
      type ViewMut<$m_lt> = $view_mut where Self: $m_lt;
      type RefMut<$rm_lt> = $rf_mut where Self: $rm_lt;

      #[inline]
      fn view_mut(&mut self) -> <$ty as $crate::ViewableMut>::ViewMut<'_> {
        __vitrina_view_mut(self)
      }

      #[inline]
      fn view_ref_mut(&mut self) -> <$ty as $crate::ViewableMut>::RefMut<'_> {
        __vitrina_view_ref_mut(self)
      }
    }
  };
  (
    @viewer [$($g:tt)*] [$ty:ty] [$($w:tt)*]
    view <$v_lt:lifetime>;
    view_ref <$r_lt:lifetime>;
  ) => {
    impl<$($g)*> __vitrina_viewers::Viewer<$ty> $($w)* {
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

      const VIEWER: __vitrina_viewers::Viewer<$ty> = {
        let _ = (
          <__vitrina_viewers::Viewer<$ty>>::view,
          <__vitrina_viewers::Viewer<$ty>>::view_ref,
        );
        __vitrina_viewers::Viewer::NEW
      };
    }

    impl<$($g)*> __vitrina_viewers::OptionViewer<$ty> $($w)* {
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

      const OPTION_VIEWER: __vitrina_viewers::OptionViewer<$ty> = {
        let _ = (
          <__vitrina_viewers::OptionViewer<$ty>>::view,
          <__vitrina_viewers::OptionViewer<$ty>>::view_ref,
        );
        __vitrina_viewers::OptionViewer::NEW
      };
    }
  };
  (
    @viewer_mut [$($g:tt)*] [$ty:ty] [$($w:tt)*]
    view_mut <$m_lt:lifetime>;
    view_ref_mut <$rm_lt:lifetime>;
  ) => {
    impl<$($g)*> __vitrina_viewers::ViewerMut<$ty> $($w)* {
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

      const VIEWER_MUT: __vitrina_viewers::ViewerMut<$ty> = {
        let _ = (
          <__vitrina_viewers::ViewerMut<$ty>>::view_mut,
          <__vitrina_viewers::ViewerMut<$ty>>::view_ref_mut,
        );
        __vitrina_viewers::ViewerMut::NEW
      };
    }

    impl<$($g)*> __vitrina_viewers::OptionViewerMut<$ty> $($w)* {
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

      const OPTION_VIEWER_MUT: __vitrina_viewers::OptionViewerMut<$ty> = {
        let _ = (
          <__vitrina_viewers::OptionViewerMut<$ty>>::view_mut,
          <__vitrina_viewers::OptionViewerMut<$ty>>::view_ref_mut,
        );
        __vitrina_viewers::OptionViewerMut::NEW
      };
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
