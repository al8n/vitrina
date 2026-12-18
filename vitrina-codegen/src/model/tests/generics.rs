//! What the model computes from an item's generics.

use syn::{Generics, Type, parse_quote};

use super::field;
use crate::GeneratedParam;

fn generics() -> Generics {
  parse_quote!(<'a, T, U: Clone, const N: usize>)
}

fn bare(ty: Type) -> bool {
  field("x", ty).is_bare_generic(&generics())
}

fn mentions(ty: Type) -> bool {
  field("x", ty).mentions_param(&generics())
}

fn names_for_tables(ty: Type) -> bool {
  field("x", ty).names_item_param(&generics())
}

#[test]
fn a_bare_generic_is_one_type_parameter() {
  assert!(bare(parse_quote!(T)));
  assert!(bare(parse_quote!(U)));
  assert!(bare(parse_quote!((T))));
  assert!(!bare(parse_quote!(N)), "a const parameter is no type");
  assert!(!bare(parse_quote!(V)), "not a parameter of the item");
  assert!(!bare(parse_quote!(Vec<T>)));
  assert!(!bare(parse_quote!(T::Assoc)));
  assert!(!bare(parse_quote!(::T)));
  assert!(!bare(parse_quote!(&'a T)));
  assert!(!field("x", parse_quote!(T)).is_bare_generic(&Generics::default()));
}

#[test]
fn a_type_mentions_a_type_or_const_parameter() {
  for ty in [
    parse_quote!(T),
    parse_quote!(Vec<T>),
    parse_quote!(&'a T),
    parse_quote!(Option<Box<U>>),
    parse_quote!([u8; N]),
    parse_quote!([u8; N + 1]),
    parse_quote!(Buf<{ N }>),
    parse_quote!(T::Assoc),
    parse_quote!(<T as Trait>::Assoc),
    parse_quote!(<Vec<u8> as Trait<T>>::Assoc),
    parse_quote!(fn(T) -> u8),
    parse_quote!(fn(u8) -> U),
    parse_quote!(Box<dyn Fn(T) -> u8>),
    parse_quote!(Box<dyn Iterator<Item = T>>),
    parse_quote!(impl Iterator<Item: Into<T>>),
    parse_quote!((u8, T)),
    parse_quote!(*const T),
    parse_quote!(my_type!(T)),
  ] {
    let ty: Type = ty;
    assert!(mentions(ty.clone()), "{}", quote::quote!(#ty));
  }
}

#[test]
fn a_type_without_a_parameter_mentions_none() {
  for ty in [
    parse_quote!(String),
    parse_quote!(&'a str),
    parse_quote!(Vec<u8>),
    parse_quote!(::T),
    parse_quote!(other::T),
    parse_quote!([u8; 4]),
    parse_quote!(fn(u8) -> u8),
    parse_quote!(Box<dyn Fn(&'a str) + 'a>),
    parse_quote!(_),
    parse_quote!(!),
  ] {
    let ty: Type = ty;
    assert!(!mentions(ty.clone()), "{}", quote::quote!(#ty));
  }
  assert!(!field("x", parse_quote!(Vec<T>)).mentions_param(&Generics::default()));
}

#[test]
fn the_generated_params() {
  assert_eq!(GeneratedParam::Value.name(), "__VitrinaV");
  assert_eq!(GeneratedParam::Item.name(), "__VitrinaI");
  assert_eq!(GeneratedParam::Lifetime.name(), "'__vitrina");
  let generics: Generics = parse_quote!(<'__vitrina, __VitrinaV, const __VitrinaI: usize>);
  for param in GeneratedParam::ALL {
    assert!(param.is_declared_in(&generics), "{param:?}");
    assert!(!param.is_declared_in(&parse_quote!(<'a, T>)), "{param:?}");
  }
  let raw_generics: Generics =
    parse_quote!(<'r#__vitrina, r#__VitrinaV, const r#__VitrinaI: usize>);
  for param in GeneratedParam::ALL {
    assert!(param.is_declared_in(&raw_generics), "{param:?}");
  }
}

#[test]
fn raw_identifier_generics_match_unraw_spellings() {
  let raw_decl: Generics = parse_quote!(<r#T, const r#N: usize>);
  assert!(field("x", parse_quote!(T)).is_bare_generic(&raw_decl));
  assert!(field("x", parse_quote!(r#T)).is_bare_generic(&raw_decl));
  assert!(field("x", parse_quote!(Vec<T>)).mentions_param(&raw_decl));
  assert!(field("x", parse_quote!([u8; N])).mentions_param(&raw_decl));

  let plain_decl: Generics = parse_quote!(<T, const N: usize>);
  assert!(field("x", parse_quote!(r#T)).is_bare_generic(&plain_decl));
  assert!(field("x", parse_quote!(Vec<r#T>)).mentions_param(&plain_decl));
  assert!(field("x", parse_quote!([u8; r#N])).mentions_param(&plain_decl));
}

#[test]
fn type_macro_and_self_projection_mention_param_when_generic() {
  for ty in [
    parse_quote!(field_ty!()),
    parse_quote!(Option<field_ty!()>),
    parse_quote!(<Self as Project>::Payload),
    parse_quote!(Self::Payload),
    parse_quote!([u8; const_len!()]),
  ] {
    let ty: Type = ty;
    assert!(mentions(ty.clone()), "{}", quote::quote!(#ty));
    assert!(
      !bare(ty.clone()),
      "not a bare type param: {}",
      quote::quote!(#ty)
    );
    assert!(
      !field("x", ty.clone()).mentions_param(&Generics::default()),
      "concrete item stays unguarded: {}",
      quote::quote!(#ty)
    );
  }
}

#[test]
fn the_tables_read_negation_and_qualified_paths_precisely() {
  // A `!` begins a macro call only after the macro's name, a path names a parameter only when its
  // first segment does, and an identifier after an apostrophe is a label or a lifetime.
  for ty in [
    parse_quote!([u8; !(usize::MAX)]),
    parse_quote!([u8; !usize::MAX]),
    parse_quote!([u8; if !(true) { 1 } else { 2 }]),
    parse_quote!(
      [u8; {
        'done: loop {
          break 'done !(usize::MAX);
        }
      }]
    ),
    parse_quote!(
      [u8; {
        'N: loop {
          break 'N 0;
        }
      }]
    ),
    parse_quote!(
      [u8; {
        'T: loop {
          break 'T !(0);
        }
      }]
    ),
    parse_quote!([u8; crate::T]),
    parse_quote!([u8; self::T]),
    parse_quote!([u8; super::T]),
    parse_quote!([u8; ::N]),
    parse_quote!([u8; <X as Y>::N]),
    parse_quote!(BTreeMap<[u8; !(usize::MAX)], fn(&str)>),
    parse_quote!(BTreeMap<[u8; crate::T], fn(&str)>),
  ] {
    let ty: Type = ty;
    assert!(!names_for_tables(ty.clone()), "{}", quote::quote!(#ty));
  }
  for ty in [
    parse_quote!([u8; N]),
    parse_quote!([u8; !N]),
    parse_quote!([u8; T::LEN]),
    parse_quote!([u8; <T as Trait>::LEN]),
    parse_quote!([u8; size_of::<T>()]),
    parse_quote!([u8; zero!()]),
    parse_quote!([u8; r#zero!()]),
    parse_quote!([u8; path::zero!()]),
    parse_quote!(
      [u8; {
        'done: loop {
          break 'done N;
        }
      }]
    ),
    parse_quote!(
      [u8; {
        'done: loop {
          break 'done zero!();
        }
      }]
    ),
    parse_quote!(Vec<T>),
    parse_quote!(&'a str),
    parse_quote!([u8; Self::LEN]),
    parse_quote!(field_ty!()),
  ] {
    let ty: Type = ty;
    assert!(names_for_tables(ty.clone()), "{}", quote::quote!(#ty));
  }
}

#[test]
fn the_other_families_keep_the_conservative_reading() {
  // 0.1.0's reading, which every family but the tables keeps: any `!` before a group, and any
  // identifier of a parameter, may name one.
  let generics = generics();
  for ty in [
    parse_quote!([u8; !(usize::MAX)]),
    parse_quote!([u8; crate::T]),
  ] {
    let ty: Type = ty;
    assert!(
      field("x", ty.clone()).mentions_generic(&generics),
      "{}",
      quote::quote!(#ty)
    );
  }
}

#[test]
fn an_item_relaxes_sized_inline_or_in_where() {
  use crate::model::relaxes_sized;

  for generics in [
    parse_quote!(<T: ?Sized>),
    parse_quote!(<'a, T: Clone + ?Sized, const N: usize>),
    parse_quote!(<T, U: ?::core::marker::Sized>),
  ] {
    let generics: Generics = generics;
    assert!(relaxes_sized(&generics), "{}", quote::quote!(#generics));
  }
  let mut generics: Generics = parse_quote!(<T>);
  generics
    .make_where_clause()
    .predicates
    .push(parse_quote!(T: ?Sized));
  assert!(relaxes_sized(&generics));

  for generics in [
    Generics::default(),
    parse_quote!(<'a, T: Sized, const N: usize>),
    parse_quote!(<T: Clone>),
  ] {
    let generics: Generics = generics;
    assert!(!relaxes_sized(&generics), "{}", quote::quote!(#generics));
  }
  let mut generics: Generics = parse_quote!(<'a, T>);
  let predicates = &mut generics.make_where_clause().predicates;
  predicates.push(parse_quote!(Vec<T>: Clone));
  predicates.push(parse_quote!(T: 'a));
  assert!(!relaxes_sized(&generics));
}

#[test]
fn a_label_or_a_const_parameters_path_names_nothing_for_the_tables() {
  // An expression's label, `'a: loop` or `break 'a`, does not use the lifetime `'a`, and `N::SIZE`
  // names a type or a module `N`: a const parameter is a value, which no path goes on from.
  let generics: Generics = parse_quote!(<'a, 'done, T, const N: usize>);
  let names = |ty: Type| field("x", ty).names_item_param(&generics);
  let mentions = |ty: Type| field("x", ty).mentions_generic(&generics);
  for ty in [
    parse_quote!(
      [u8; {
        'done: loop {
          break 'done !(usize::MAX);
        }
      }]
    ),
    parse_quote!(
      [u8; {
        'a: loop {
          break 'a 0;
        }
      }]
    ),
    parse_quote!([u8; { 'a: { break 'a 0 } }]),
    parse_quote!(
      [u8; {
        'a: loop {
          continue 'a;
        }
      }]
    ),
    parse_quote!([u8; N::SIZE]),
    parse_quote!(Buf<{ N::SIZE }>),
    parse_quote!(BTreeMap<[u8; N::SIZE], fn(&str)>),
  ] {
    let ty: Type = ty;
    assert!(!names(ty.clone()), "{}", quote::quote!(#ty));
    assert!(
      mentions(ty.clone()),
      "0.1.0's reading: {}",
      quote::quote!(#ty)
    );
  }
  for ty in [
    parse_quote!(&'a str),
    parse_quote!(Cow<'done, str>),
    parse_quote!([u8; N]),
    parse_quote!([u8; { N + 1 }]),
    parse_quote!([u8; T::SIZE]),
    parse_quote!([u8; <T as Trait>::SIZE]),
    parse_quote!(
      [u8; {
        'a: loop {
          break 'a N;
        }
      }]
    ),
  ] {
    let ty: Type = ty;
    assert!(names(ty.clone()), "{}", quote::quote!(#ty));
  }
}

#[test]
fn a_relaxed_parameter_is_one_declared_unsized() {
  use crate::model::is_relaxed_param;

  let mut generics: Generics = parse_quote!(<T: ?Sized, U, V: Clone, W>);
  generics
    .make_where_clause()
    .predicates
    .push(parse_quote!(W: ?Sized));
  for ty in [parse_quote!(T), parse_quote!((T)), parse_quote!(W)] {
    let ty: Type = ty;
    assert!(is_relaxed_param(&ty, &generics), "{}", quote::quote!(#ty));
  }
  for ty in [
    parse_quote!(U),
    parse_quote!(V),
    parse_quote!(Box<T>),
    parse_quote!(T::Out),
    parse_quote!(&'a T),
    parse_quote!((u8, T)),
    parse_quote!(X),
  ] {
    let ty: Type = ty;
    assert!(!is_relaxed_param(&ty, &generics), "{}", quote::quote!(#ty));
  }
}
