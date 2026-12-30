//! The layer traits, `Layer`, `Nested` and `Keyed`, and their impls.

pub mod layer;

/// One layer of a type.
///
/// Every layer is [`Nested`], with one type inside, or [`Keyed`], with a key and a value: `Keyed`
/// when its kind is [`layer::Map`], and `Nested` otherwise. An impl states its own layer and no
/// more: an `Option<Vec<T>>` is [`layer::Nullable`], and the `Vec<T>` inside it is
/// [`layer::List`].
///
/// # Dispatch on the kind
///
/// The compiler does not read `Kind` when it checks that impls do not overlap, so a crate cannot
/// write one blanket impl over `Nested` and another over `Keyed`. It writes one over `Layer`, with
/// the kind as the parameter of a helper trait:
///
/// ```
/// use vitrina::{Keyed, Layer, Nested, layer};
///
/// trait Describe {
///   fn describe() -> &'static str;
/// }
///
/// trait DescribeAs<K> {
///   fn describe_as() -> &'static str;
/// }
///
/// impl<T: Layer + DescribeAs<<T as Layer>::Kind> + ?Sized> Describe for T {
///   fn describe() -> &'static str {
///     <T as DescribeAs<<T as Layer>::Kind>>::describe_as()
///   }
/// }
///
/// impl<T: Nested<Kind = layer::Nullable> + ?Sized> DescribeAs<layer::Nullable> for T {
///   fn describe_as() -> &'static str {
///     "nullable"
///   }
/// }
///
/// impl<T: Nested<Kind = layer::List> + ?Sized> DescribeAs<layer::List> for T {
///   fn describe_as() -> &'static str {
///     "a list"
///   }
/// }
///
/// impl<T: Keyed + ?Sized> DescribeAs<layer::Map> for T {
///   fn describe_as() -> &'static str {
///     "a map"
///   }
/// }
///
/// assert_eq!(<Option<u8> as Describe>::describe(), "nullable");
/// assert_eq!(<[u8] as Describe>::describe(), "a list");
/// ```
///
/// # Which types have an impl
///
/// - A type whose values are in memory. A view that computes its items cannot lend them, and
///   states no layer.
/// - Never a type through a blanket impl: vitrina has none for these traits, in every release, so
///   a crate may implement them for each of its own types. vitrina may add an impl for a type of
///   another crate in any release, and reserves `Pin<P>`.
/// - Not [`Presence`](crate::Presence) or [`Given`](crate::Given), which are inputs and not what a column holds.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a layer",
  label = "this type does not implement `vitrina::Layer`",
  note = "an `Option`, a list, a set, a map and a pointer are layers; for a type of your own, implement `vitrina::Layer`, and `vitrina::Nested` or `vitrina::Keyed` with it"
)]
pub trait Layer {
  /// The kind of this layer.
  type Kind: layer::Kind;
}

/// A layer with one type inside: every kind but [`layer::Map`].
///
/// `visit` takes `this` and not `self`, so it is not a method, and importing this trait changes no
/// method call. A call names the trait:
///
/// ```
/// use vitrina::Nested;
///
/// let list = [1, 2, 3];
/// let mut sum = 0;
/// let stopped = Nested::visit(&list, &mut |item| {
///   sum += *item;
///   *item == 2
/// });
/// assert!(stopped);
/// assert_eq!(sum, 3);
/// ```
///
/// A reference is a layer of its own, [`layer::Pointer`], where the argument is a reference to a
/// reference. `Nested::visit(&list, ..)` visits the items of the list, and
/// `Nested::visit(&&list, ..)` visits the list.
///
/// The closure is a `dyn` one, so that each impl is compiled once, and a walk that hands its
/// closure down a recursive type compiles.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a layer with one type inside",
  label = "this type does not implement `vitrina::Nested`",
  note = "a map has a key and a value inside, and implements `vitrina::Keyed`"
)]
pub trait Nested: Layer {
  /// The type inside.
  type Inside: ?Sized;

  /// Calls `f` with each value inside, in the container's own order, until it answers `true`;
  /// says whether it did.
  fn visit<'a>(this: &'a Self, f: &mut dyn FnMut(&'a Self::Inside) -> bool) -> bool;
}

/// A layer with a key and a value inside: a map.
///
/// `visit` is not a method, as [`Nested`]'s is not. A call names the trait:
/// `Keyed::visit(&map, &mut |key, value| ..)`.
///
/// [`Mapping`](crate::Mapping), the trait of a map's methods, has a `Key` and a `Value` too. Code
/// that is bounded on both names one of them: `<M as Keyed>::Key`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a layer with a key and a value inside",
  label = "this type does not implement `vitrina::Keyed`",
  note = "only a map is one: an `Option` or a pointer around a map is a layer of its own, and implements `vitrina::Nested`"
)]
pub trait Keyed: Layer<Kind = layer::Map> {
  /// The type of a key.
  type Key: ?Sized;

  /// The type of a value.
  type Value: ?Sized;

  /// Calls `f` with each key and its value, in the container's own order, until it answers `true`;
  /// says whether it did.
  fn visit<'a>(this: &'a Self, f: &mut dyn FnMut(&'a Self::Key, &'a Self::Value) -> bool) -> bool;
}

// One row for each type: its attributes, the generics of its impls, the type, and what it is.

// A container whose `iter` lends the values inside.
macro_rules! containers {
  ($($(#[$attr:meta])* [$($g:tt)*] $ty:ty: $kind:ident of $inside:ty;)+) => {
    $(
      $(#[$attr])*
      impl<$($g)*> Layer for $ty {
        type Kind = layer::$kind;
      }

      $(#[$attr])*
      impl<$($g)*> Nested for $ty {
        type Inside = $inside;

        fn visit<'a>(this: &'a Self, f: &mut dyn FnMut(&'a Self::Inside) -> bool) -> bool {
          this.iter().any(f)
        }
      }
    )+
  };
}

// A pointer to one value, which may be unsized.
macro_rules! pointers {
  ($($(#[$attr:meta])* [$($g:tt)*] $ty:ty => $inside:ty;)+) => {
    $(
      $(#[$attr])*
      impl<$($g)*> Layer for $ty {
        type Kind = layer::Pointer;
      }

      $(#[$attr])*
      impl<$($g)*> Nested for $ty {
        type Inside = $inside;

        fn visit<'a>(this: &'a Self, f: &mut dyn FnMut(&'a Self::Inside) -> bool) -> bool {
          f(this)
        }
      }
    )+
  };
}

// A map whose `iter` lends its keys and values.
#[cfg(any(feature = "std", feature = "alloc", feature = "indexmap_2"))]
macro_rules! maps {
  ($($(#[$attr:meta])* [$($g:tt)*] $ty:ty: $key:ty => $value:ty;)+) => {
    $(
      $(#[$attr])*
      impl<$($g)*> Layer for $ty {
        type Kind = layer::Map;
      }

      $(#[$attr])*
      impl<$($g)*> Keyed for $ty {
        type Key = $key;
        type Value = $value;

        fn visit<'a>(
          this: &'a Self,
          f: &mut dyn FnMut(&'a Self::Key, &'a Self::Value) -> bool,
        ) -> bool {
          this.iter().any(|(key, value)| f(key, value))
        }
      }
    )+
  };
}

containers! {
  [T] Option<T>: Nullable of T;
  [T] [T]: List of T;
  [T, const N: usize] [T; N]: List of T;
}

pointers! {
  [T: ?Sized] &T => T;
  [T: ?Sized] &mut T => T;
}

#[cfg(all(
  any(feature = "std", feature = "alloc"),
  not(feature = "allocator_api")
))]
containers! {
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  [T] std::vec::Vec<T>: List of T;
}

#[cfg(all(any(feature = "std", feature = "alloc"), feature = "allocator_api"))]
containers! {
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  [T, A: core::alloc::Allocator] std::vec::Vec<T, A>: List of T;
}

#[cfg(any(feature = "std", feature = "alloc"))]
containers! {
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  [T] std::collections::BTreeSet<T>: Set of T;
}

#[cfg(all(
  any(feature = "std", feature = "alloc"),
  not(feature = "allocator_api")
))]
pointers! {
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  [T: ?Sized] std::boxed::Box<T> => T;
}

#[cfg(all(any(feature = "std", feature = "alloc"), feature = "allocator_api"))]
pointers! {
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  [T: ?Sized, A: core::alloc::Allocator] std::boxed::Box<T, A> => T;
}

#[cfg(any(feature = "std", feature = "alloc"))]
pointers! {
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  [T: ?Sized] std::rc::Rc<T> => T;
}

#[cfg(all(target_has_atomic = "ptr", any(feature = "std", feature = "alloc")))]
pointers! {
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  [T: ?Sized] std::sync::Arc<T> => T;
}

#[cfg(any(feature = "std", feature = "alloc"))]
maps! {
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  [K, V] std::collections::BTreeMap<K, V>: K => V;
}

#[cfg(feature = "std")]
containers! {
  #[cfg_attr(docsrs, doc(cfg(feature = "std")))]
  [T, S] std::collections::HashSet<T, S>: Set of T;
}

#[cfg(feature = "std")]
maps! {
  #[cfg_attr(docsrs, doc(cfg(feature = "std")))]
  [K, V, S] std::collections::HashMap<K, V, S>: K => V;
}

#[cfg(feature = "smallvec_1")]
containers! {
  #[cfg_attr(docsrs, doc(cfg(feature = "smallvec_1")))]
  [A: smallvec_1::Array] smallvec_1::SmallVec<A>: List of A::Item;
}

#[cfg(feature = "arrayvec_0_7")]
containers! {
  #[cfg_attr(docsrs, doc(cfg(feature = "arrayvec_0_7")))]
  [T, const N: usize] arrayvec_0_7::ArrayVec<T, N>: List of T;
}

#[cfg(feature = "indexmap_2")]
containers! {
  #[cfg_attr(docsrs, doc(cfg(feature = "indexmap_2")))]
  [T, S] indexmap_2::IndexSet<T, S>: Set of T;
}

#[cfg(feature = "indexmap_2")]
maps! {
  #[cfg_attr(docsrs, doc(cfg(feature = "indexmap_2")))]
  [K, V, S] indexmap_2::IndexMap<K, V, S>: K => V;
}

/// What is no layer. Each case differs from the twin above it in one type or one `&`, and only the
/// twin compiles.
///
/// `Presence`, so that one does not pass where a column's type is expected:
///
/// ```
/// fn is_layer<L: vitrina::Layer>() {}
/// is_layer::<Option<u8>>();
/// ```
///
/// ```compile_fail,E0277
/// fn is_layer<L: vitrina::Layer>() {}
/// is_layer::<vitrina::Presence<u8>>();
/// ```
///
/// A reference that is itself the argument:
///
/// ```
/// let number: &u8 = &1;
/// assert!(vitrina::Nested::visit(&number, &mut |_| true));
/// ```
///
/// ```compile_fail,E0277
/// let number: &u8 = &1;
/// assert!(vitrina::Nested::visit(number, &mut |_| true));
/// ```
#[cfg(doctest)]
mod must_not_compile {}
