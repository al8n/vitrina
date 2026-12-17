use quote::quote;
use syn::{Expr, Generics, Type, parse_quote};

use super::mentions;

#[test]
fn finds_only_parameter_references_in_visible_syntax() {
  let generics: Generics = parse_quote!(<'a, T, const N: usize>);
  for (input, expected) in [
    ("[u8; !(usize::MAX)]", false),
    ("[u8; crate::T]", false),
    ("[u8; T]", false),
    ("[u8; N]", true),
    ("[u8; r#N]", true),
    ("[u8; T::CONST]", true),
    ("[u8; foo.T]", false),
    ("[u8; foo.T()]", false),
    ("Tag<N>", true),
    ("Vec<T>", true),
    ("&'r#a str", true),
    ("<T as Trait>::Out", true),
    ("<crate::T as Trait>::Out", false),
    ("Self::Output", true),
    ("[u8; { 'a: loop { break 'a 0; } }]", false),
    ("[u8; { #[cfg(T)] 2 }]", false),
    ("[u8; n!(tokens)]", true),
    ("piece!(tokens)", true),
  ] {
    let ty: Type = syn::parse_str(input).unwrap();
    assert_eq!(mentions(&ty, &generics), expected, "{input}");
  }
}

#[test]
fn opaque_syntax_requires_an_item_parameter_to_be_conservative() {
  let generic: Generics = parse_quote!(<T>);
  let concrete = Generics::default();
  for input in ["piece!(tokens)", "[u8; n!(tokens)]", "Self::Output"] {
    let ty: Type = syn::parse_str(input).unwrap();
    assert!(mentions(&ty, &generic), "{input}");
    assert!(!mentions(&ty, &concrete), "{input}");
  }
  let verbatim = Type::Verbatim(quote!(opaque));
  assert!(mentions(&verbatim, &generic));
  assert!(!mentions(&verbatim, &concrete));
  let mut array: Type = parse_quote!([u8; 0]);
  if let Type::Array(array) = &mut array {
    array.len = Expr::Verbatim(quote!(opaque));
  }
  assert!(mentions(&array, &generic));
  assert!(!mentions(&array, &concrete));
}
