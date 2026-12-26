//! The enum whose variants hold structs: what is written for the enum and for each struct. The
//! texts are compiled and called in `vitrina/tests/shared/variants.rs`, through the macro.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemEnum, parse_quote};
use vitrina_codegen::{Rule, VariantStructSpec, VariantStructs};

use super::common::{ident, pretty};

#[track_caller]
fn check(model: &VariantStructs, expected: TokenStream) {
  assert_eq!(pretty(model.emit_item().unwrap()), pretty(expected));
}

fn rule(item: ItemEnum) -> Rule {
  let err = VariantStructs::new(item).emit_item().unwrap_err();
  err.rule().clone()
}

#[test]
fn a_variant_with_named_fields_holds_a_struct() {
  check(
    &VariantStructs::new(parse_quote! {
      #[derive(Clone, Debug, PartialEq, Eq, View)]
      #[view(unwrap, try_unwrap)]
      #[must_use]
      pub enum ModelError {
        /// The key has another size than was said.
        #[view(unwrap(name = size))]
        KeySize {
          /// The name.
          #[view(set)]
          definition: String,
          has: usize,
        } = 3,
        Empty,
        Io(io::ErrorKind),
      }
    }),
    quote! {
      #[derive(Clone, Debug, PartialEq, Eq, View)]
      #[view(unwrap, try_unwrap)]
      #[must_use]
      pub enum ModelError {
        /// The key has another size than was said.
        #[view(unwrap(name = size))]
        KeySize(KeySize) = 3,
        Empty,
        Io(io::ErrorKind),
      }

      /// The key has another size than was said.
      #[derive(Clone, Debug, PartialEq, Eq, ::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      pub struct KeySize {
        /// The name.
        #[view(set)]
        definition: String,
        has: usize,
      }
    },
  );
}

#[test]
fn a_struct_takes_the_common_derives_and_those_asked_for() {
  let mut model = VariantStructs::new(parse_quote! {
    #[derive(core::clone::Clone, Copy, Default, Serialize)]
    #[derive(PartialOrd, Ord, Hash)]
    #[cfg_attr(feature = "extra", derive(Debug, Serialize), derive(Deserialize))]
    enum E {
      A { a: u8 },
      B { b: u8 },
      #[default]
      C,
    }
  })
  .with_derives(vec![parse_quote!(Serialize), parse_quote!(Copy)]);
  model
    .spec_mut(1)
    .push_derive(parse_quote!(Serialize))
    .push_derive(parse_quote!(Default))
    .set_view(TokenStream::new());
  check(
    &model.with_view(quote!(new, set)),
    quote! {
      #[derive(core::clone::Clone, Copy, Default, Serialize)]
      #[derive(PartialOrd, Ord, Hash)]
      #[cfg_attr(feature = "extra", derive(Debug, Serialize), derive(Deserialize))]
      enum E {
        A(A),
        B(B),
        #[default]
        C,
      }

      #[derive(core::clone::Clone, Copy, PartialOrd, Ord, Hash, Serialize, ::vitrina::View)]
      #[cfg_attr(feature = "extra", derive(Debug))]
      #[view(new, set)]
      struct A { a: u8 }

      #[derive(core::clone::Clone, Copy, PartialOrd, Ord, Hash, Serialize, Default, ::vitrina::View)]
      #[cfg_attr(feature = "extra", derive(Debug))]
      #[view()]
      struct B { b: u8 }
    },
  );
}

#[test]
fn names_and_the_runtime_path_are_options() {
  let mut model = VariantStructs::new(parse_quote! {
    pub(super) enum E {
      A { a: u8 },
      r#B { b: u8 },
    }
  })
  .with_prefix(ident("Model"))
  .with_suffix(ident("Error"))
  .with_crate_path(parse_quote!(crate::runtime));
  model.spec_mut(1).set_rename(ident("Other"));
  check(
    &model,
    quote! {
      pub(super) enum E {
        A(ModelAError),
        r#B(Other),
      }

      #[derive(crate::runtime::View)]
      #[view(crate = crate::runtime, new(vis = pub(crate)))]
      pub(super) struct ModelAError { a: u8 }

      #[derive(crate::runtime::View)]
      #[view(crate = crate::runtime, new(vis = pub(crate)))]
      pub(super) struct Other { b: u8 }
    },
  );
}

#[test]
fn a_struct_takes_the_parameters_its_fields_use() {
  check(
    &VariantStructs::new(parse_quote! {
      enum E<'a, 'b: 'a, T: Clone + Into<U>, U, I, const N: usize, V = Vec<U>, W = u8>
      where
        T: Debug + From<U>,
        U: Default,
        (T, W): Pair,
        'b: 'a,
        [u8; N]: Sized,
      {
        One { t: &'b T },
        Both { t: T, u: U },
        Row { row: [u8; N], text: &'a str },
        Projected { item: <I as Iterator>::Item, other: crate::T },
        Defaults { v: V, w: W },
        Last { w: W },
        Macro { m: ty!(&'a T) },
        None { n: N::Size },
      }
    }),
    quote! {
      enum E<'a, 'b: 'a, T: Clone + Into<U>, U, I, const N: usize, V = Vec<U>, W = u8>
      where
        T: Debug + From<U>,
        U: Default,
        (T, W): Pair,
        'b: 'a,
        [u8; N]: Sized,
      {
        One(One<'b, T>),
        Both(Both<T, U>),
        Row(Row<'a, { N }>),
        Projected(Projected<I>),
        Defaults(Defaults<V, W>),
        Last(Last<W>),
        Macro(Macro<'a, T>),
        None(None),
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct One<'b, T: Clone>
      where
        T: Debug,
      {
        t: &'b T,
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Both<T: Clone + Into<U>, U>
      where
        T: Debug + From<U>,
        U: Default,
      {
        t: T,
        u: U,
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Row<'a, const N: usize>
      where
        [u8; N]: Sized,
      {
        row: [u8; N],
        text: &'a str,
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Projected<I> {
        item: <I as Iterator>::Item,
        other: crate::T,
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Defaults<V, W = u8> {
        v: V,
        w: W,
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Last<W = u8> {
        w: W,
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Macro<'a, T: Clone>
      where
        T: Debug,
      {
        m: ty!(&'a T),
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct None {
        n: N::Size,
      }
    },
  );
}

#[test]
fn a_default_that_is_dropped_takes_those_before_it() {
  check(
    &VariantStructs::new(parse_quote! {
      enum E<A, B = u8, C = Vec<A>, D = u16> {
        X { b: B, c: C, d: D },
      }
    }),
    quote! {
      enum E<A, B = u8, C = Vec<A>, D = u16> {
        X(X<B, C, D>),
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct X<B, C, D = u16> {
        b: B,
        c: C,
        d: D,
      }
    },
  );
}

#[test]
fn self_is_the_enum_with_its_parameters() {
  check(
    &VariantStructs::new(parse_quote! {
      enum Tree<'a, T: PartialEq<Self>, const N: usize> {
        Node { left: Option<Box<Self>>, #[view(get(type = &Self))] size: [u8; Self::SIZE] },
        Leaf { value: &'a [T; N] },
        Other(Box<Self>),
      }
    }),
    quote! {
      enum Tree<'a, T: PartialEq<Self>, const N: usize> {
        Node(Node<'a, T, { N }>),
        Leaf(Leaf<'a, T, { N }>),
        Other(Box<Self>),
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Node<'a, T: PartialEq<Tree::<'a, T, { N }> >, const N: usize> {
        left: Option<Box<Tree::<'a, T, { N }> > >,
        #[view(get(type = &Self))]
        size: [u8; Tree::<'a, T, { N }>::SIZE],
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Leaf<'a, T: PartialEq<Tree::<'a, T, { N }> >, const N: usize> {
        value: &'a [T; N],
      }
    },
  );
}

#[test]
fn cfgs_and_lint_levels_reach_the_struct() {
  check(
    &VariantStructs::new(parse_quote! {
      #[allow(dead_code)]
      #[expect(missing_docs)]
      #[cfg(unix)]
      #[repr(C)]
      #[cfg_attr(test, non_exhaustive, deny(unused), cfg(debug_assertions))]
      enum E {
        #[cfg(feature = "a")]
        #[doc(alias = "first")]
        #[warn(unused_mut)]
        #[expect(unused_variables)]
        #[serde(rename = "a")]
        #[cfg_attr(docsrs, doc(cfg(feature = "a")))]
        A {
          #[cfg(test)]
          a: u8,
          b: u8,
        },
      }
    }),
    quote! {
      #[allow(dead_code)]
      #[expect(missing_docs)]
      #[cfg(unix)]
      #[repr(C)]
      #[cfg_attr(test, non_exhaustive, deny(unused), cfg(debug_assertions))]
      enum E {
        #[cfg(feature = "a")]
        #[doc(alias = "first")]
        #[warn(unused_mut)]
        #[expect(unused_variables)]
        #[serde(rename = "a")]
        #[cfg_attr(docsrs, doc(cfg(feature = "a")))]
        A(A),
      }

      #[cfg(unix)]
      #[cfg_attr(test, cfg(debug_assertions))]
      #[cfg(feature = "a")]
      #[doc(alias = "first")]
      #[cfg_attr(docsrs, doc(cfg(feature = "a")))]
      #[derive(::vitrina::View)]
      #[allow(dead_code)]
      #[cfg_attr(test, deny(unused))]
      #[warn(unused_mut)]
      #[view(new(vis = pub(crate)))]
      struct A {
        #[cfg(test)]
        a: u8,
        b: u8,
      }
    },
  );
}

#[test]
fn what_cannot_be_a_struct_is_refused() {
  assert_eq!(
    rule(parse_quote!(
      enum E {
        A {},
      }
    )),
    Rule::EmptyNamedVariant
  );
  assert_eq!(
    rule(parse_quote!(
      enum E {
        #[non_exhaustive]
        A { a: u8 },
      }
    )),
    Rule::NonExhaustiveVariant
  );
  assert_eq!(
    rule(parse_quote!(
      enum E {
        #[cfg_attr(unix, non_exhaustive)]
        A { a: u8 },
      }
    )),
    Rule::NonExhaustiveVariant
  );
  assert_eq!(
    rule(parse_quote!(
      enum E {
        A { a: u8, pub b: u8 },
      }
    )),
    Rule::VisibilityInVariant
  );
  assert_eq!(
    rule(parse_quote!(
      enum E {
        E { a: u8 },
      }
    )),
    Rule::VariantStructNameTaken(ident("E"))
  );
  assert_eq!(
    rule(parse_quote!(
      enum E<T> {
        T { a: u8 },
        B(T),
      }
    )),
    Rule::VariantStructNameTaken(ident("T"))
  );
  assert_eq!(
    rule(parse_quote!(
      enum Event<T> {
        Progress {
          id: u64,
          #[cfg(feature = "detail")]
          detail: T,
        },
        Done(T),
      }
    )),
    Rule::VariantCfgOnlyParam(ident("detail"), String::from("T"))
  );
  assert_eq!(
    rule(parse_quote!(
      enum E<E> {
        Leaf(E),
        Link { next: Box<Self> },
      }
    )),
    Rule::VariantSelfHiddenByParam(ident("E"))
  );

  let mut model = VariantStructs::new(parse_quote!(
    enum E {
      A,
      B { b: u8 },
    }
  ));
  *model.spec_mut(0) = VariantStructSpec::new().with_rename(ident("X"));
  let err = model.check().unwrap_err();
  assert_eq!(err.rule(), &Rule::VariantStructWithoutFields);
  assert_eq!(
    err.to_string(),
    "variant `A`: `#[variant(...)]` configures the struct of a variant with named fields, and this \
     variant has none: remove it"
  );
}

#[test]
fn two_structs_share_a_name_only_under_different_cfgs() {
  assert_eq!(
    rule(parse_quote! {
      enum E {
        #[cfg(unix)]
        A { a: u8 },
        A { b: u8 },
      }
    }),
    Rule::DuplicateVariantStruct(ident("A"))
  );
  assert_eq!(
    rule(parse_quote! {
      enum E {
        #[cfg(unix)]
        A { a: u8 },
        #[cfg(unix)]
        A { b: u8 },
      }
    }),
    Rule::DuplicateVariantStruct(ident("A"))
  );
  let model = VariantStructs::new(parse_quote! {
    enum E {
      #[cfg(unix)]
      A { a: u8 },
      #[cfg(not(unix))]
      A { b: u8 },
    }
  });
  model.check().unwrap();
}

#[test]
fn one_segment_value_path_in_expr_marks_const_params_alone() {
  check(
    &VariantStructs::new(parse_quote! {
      enum Packet<N, const M: usize> {
        Fixed {
          #[view(get(by = ref))]
          bytes: [u8; N],
        },
        ConstSized {
          #[view(get(by = ref))]
          bytes: [u8; M],
        },
        AssocSized {
          #[view(get(by = ref))]
          bytes: [u8; N::SIZE],
        },
        TurbofishSized {
          #[view(get(by = ref))]
          bytes: [u8; core::mem::size_of::<N>()],
        },
        SingleSegTurbofish {
          #[view(get(by = ref))]
          bytes: [u8; size_of::<N>()],
        },
        Other(N),
      }
    }),
    quote! {
      enum Packet<N, const M: usize> {
        Fixed(Fixed),
        ConstSized(ConstSized<{ M }>),
        AssocSized(AssocSized<N>),
        TurbofishSized(TurbofishSized<N>),
        SingleSegTurbofish(SingleSegTurbofish<N>),
        Other(N),
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct Fixed {
        #[view(get(by = ref))]
        bytes: [u8; N],
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct ConstSized<const M: usize> {
        #[view(get(by = ref))]
        bytes: [u8; M],
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct AssocSized<N> {
        #[view(get(by = ref))]
        bytes: [u8; N::SIZE],
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct TurbofishSized<N> {
        #[view(get(by = ref))]
        bytes: [u8; core::mem::size_of::<N>()],
      }

      #[derive(::vitrina::View)]
      #[view(new(vis = pub(crate)))]
      struct SingleSegTurbofish<N> {
        #[view(get(by = ref))]
        bytes: [u8; size_of::<N>()],
      }
    },
  );
}
