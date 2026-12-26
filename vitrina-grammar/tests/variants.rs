//! `parse_variants`: the options of `#[variants(...)]` and `#[variant(...)]`, and where each
//! refusal falls.

use quote::ToTokens;
use syn::parse_quote;
use vitrina_codegen::VariantStructs;
use vitrina_grammar::parse_variants;

fn tokens(src: &str) -> proc_macro2::TokenStream {
  src.parse().expect("valid Rust tokens")
}

fn parse(args: &str, item: &str) -> VariantStructs {
  parse_variants(tokens(args), tokens(item)).expect("a valid enum")
}

/// The source text a refusal falls on, and its message.
#[track_caller]
fn refusal(args: &str, item: &str) -> (String, String) {
  let err = parse_variants(tokens(args), tokens(item)).expect_err("a refusal");
  let text = err.span().source_text().expect("a span in the source");
  (text, err.to_string())
}

#[track_caller]
fn check_refusal(args: &str, item: &str, at: &str, message: &str) {
  let (text, found) = refusal(args, item);
  assert_eq!(text, at, "{found}");
  assert!(found.contains(message), "{found:?} lacks {message:?}");
}

#[test]
fn options_are_read_bare_and_quoted() {
  let bare = "prefix = Model, suffix = Error, derive(Serialize, serde::Deserialize), \
              view(new, set), crate = crate::runtime,";
  let quoted = r#"prefix = "Model", suffix = "Error", derive(Serialize), derive(serde::Deserialize),
                  view(new, set), crate = "crate::runtime""#;
  for args in [bare, quoted] {
    let model = parse(args, "enum E { A { a: u8 } }");
    assert_eq!(model.prefix().unwrap(), "Model");
    assert_eq!(model.suffix().unwrap(), "Error");
    assert_eq!(model.struct_ident(0), "ModelAError");
    let derives: [syn::Path; 2] = [parse_quote!(Serialize), parse_quote!(serde::Deserialize)];
    assert_eq!(model.derives(), derives);
    assert_eq!(model.view().unwrap().to_string(), "new , set");
    let path: syn::Path = parse_quote!(crate::runtime);
    assert_eq!(model.crate_path(), Some(&path));
  }
}

#[test]
fn a_variants_options_are_taken_off_it() {
  let model = parse(
    "suffix = Error",
    r#"enum E {
      #[doc = "First."]
      #[variant(rename = First, derive(Default))]
      #[variant(view())]
      A { a: u8 },
      #[variant]
      B { b: u8 },
      #[variant(rename = "Third")]
      C { c: u8 },
      D(u8),
    }"#,
  );
  let names: Vec<String> = (0..3).map(|i| model.struct_ident(i).to_string()).collect();
  assert_eq!(names, ["First", "BError", "Third"]);
  assert_eq!(model.spec(0).derives().len(), 1);
  assert!(model.spec(0).view().unwrap().is_empty());
  assert!(model.spec(1).view().is_none());
  let item = model.item().to_token_stream().to_string();
  assert!(!item.contains("variant"), "{item}");
  assert_eq!(model.item().variants[0].attrs.len(), 1);
}

#[test]
fn only_an_enum_is_taken() {
  check_refusal("", "pub struct S { a: u8 }", "struct", "takes an enum");
  check_refusal("", "union U { a: u8 }", "union", "takes an enum");
  check_refusal("", "fn f() {}", "fn f() {}", "takes an enum");
}

#[test]
fn unknown_misplaced_and_repeated_options_are_refused() {
  let item = "enum E { A { a: u8 } }";
  check_refusal("names = X", item, "names", "`names` is not a vitrina word");
  check_refusal(
    "rename = X",
    item,
    "rename",
    "`rename` is not allowed at type level",
  );
  for option in ["prefix = X", "suffix = X", "view(new)", "crate = ::vitrina"] {
    let (_, message) = refusal(&format!("{option}, {option}"), item);
    assert!(message.contains("is given twice"), "{message}");
  }
  let on_a_variant = |options: &str| format!("enum E {{ #[variant({options})] A {{ a: u8 }} }}");
  check_refusal(
    "",
    &on_a_variant("prefix = X"),
    "prefix",
    "belongs at enum type level",
  );
  check_refusal(
    "",
    &on_a_variant("name = X"),
    "name",
    "`name` is not a vitrina word",
  );
  check_refusal(
    "",
    &on_a_variant("rename = X, r#rename = Y"),
    "r#rename",
    "`rename` is given twice",
  );
}

#[test]
fn a_variant_that_gets_no_struct_takes_no_options() {
  let message = "this variant has none";
  check_refusal("", "enum E { #[variant] A }", "variant", message);
  check_refusal(
    "",
    "enum E { #[variant(rename = X)] A(u8) }",
    "variant",
    message,
  );
}

#[test]
fn what_cannot_be_a_struct_is_refused_at_its_token() {
  check_refusal("", "enum E { A {} }", "{}", "write it as a unit variant");
  check_refusal(
    "",
    "enum E { #[cfg_attr(unix, non_exhaustive)] A { a: u8 } }",
    "non_exhaustive",
    "already leaves it open",
  );
  check_refusal(
    "",
    "enum E { A { a: u8, pub(crate) b: u8 } }",
    "pub(crate)",
    "take no visibility",
  );
  let vis = "enum E<T> where T: Copy { A(T), #[doc = \"B.\"] pub B { b: u8 } }";
  check_refusal("", vis, "pub", "take no visibility");
}

#[test]
fn a_taken_name_is_refused_at_the_variant() {
  check_refusal(
    "",
    "enum E { A(u8), E { a: u8 } }",
    "E",
    "would be named `E`",
  );
  check_refusal(
    "prefix = Model",
    "enum ModelKey { Key { a: u8 } }",
    "Key",
    "would be named `ModelKey`",
  );
  check_refusal(
    "",
    "enum E { A { a: u8 }, #[variant(rename = A)] B { b: u8 } }",
    "B",
    "two variants would each give a struct named `A`",
  );
  // Tuple and unit variants give no struct.
  parse("", "enum E { E(u8), A { a: u8 } }");
}

#[test]
fn a_fields_type_keeps_its_place_in_the_source() {
  let src = "enum E {\n  A {\n    a: Missing,\n  },\n}";
  let tokens = parse("", src).emit_item().unwrap();
  let file: syn::File = syn::parse2(tokens).unwrap();
  let Some(syn::Item::Struct(item)) = file.items.last() else {
    panic!("the struct comes last");
  };
  let syn::Type::Path(ty) = &item.fields.iter().next().unwrap().ty else {
    panic!("a path");
  };
  let start = ty.path.segments[0].ident.span().start();
  assert_eq!((start.line, start.column), (3, 7));
}

#[test]
fn a_param_used_only_under_cfg_is_refused_at_the_field() {
  check_refusal(
    "",
    r#"enum Event<T> {
      Progress { id: u64, #[cfg(feature = "detail")] detail: T },
      Done(T),
    }"#,
    "detail",
    "cannot evaluate `#[cfg]`",
  );
  check_refusal(
    "",
    r#"enum Event<'a> {
      Progress { id: u64, #[cfg(feature = "detail")] detail: &'a str },
      Done(&'a str),
    }"#,
    "detail",
    "cannot evaluate `#[cfg]`",
  );
  check_refusal(
    "",
    r#"enum Event<T> {
      Progress { id: u64, #[cfg_attr(unix, cfg(feature = "detail"))] detail: T },
      Done(T),
    }"#,
    "detail",
    "cannot evaluate `#[cfg]`",
  );
  check_refusal(
    "",
    r#"enum Event<T> {
      Progress { #[cfg(feature = "detail")] next: Box<Self> },
      Done(T),
    }"#,
    "next",
    "cannot evaluate `#[cfg]`",
  );
  // Allowed: an ungated field also uses `T`, or the `cfg` is on the variant itself, or the
  // cfg-only parameter is a const parameter (which does not require a field use).
  parse(
    "",
    r#"enum Event<T, const N: usize> {
      Progress { primary: T, #[cfg(feature = "detail")] extra: T, #[cfg(feature = "buf")] buf: [u8; N] },
      #[cfg(feature = "detail")]
      DetailOnly { detail: T },
      Done(T),
    }"#,
  );
}

#[test]
fn a_type_param_named_like_the_enum_is_refused_where_self_is_rewritten() {
  for src in [
    "enum E<E> {\n  Leaf(E),\n  Link { next: Box<Self> },\n}",
    "enum E<E: PartialEq<Self>> {\n  Leaf(E),\n  Link { value: E },\n}",
    "enum E<E> where E: PartialEq<Self> {\n  Leaf(E),\n  Link { value: E },\n}",
  ] {
    let err = parse_variants(tokens(""), tokens(src)).expect_err("a refusal");
    assert_eq!(err.span().source_text().as_deref(), Some("E"), "{src}");
    let start = err.span().start();
    assert_eq!(
      (start.line, start.column),
      (1, 7),
      "span must point at the type parameter, not the enum name: {src}"
    );
    assert!(
      err.to_string().contains("has the enum's name"),
      "{src}: {err}"
    );
  }

  // Allowed: no generated struct rewrites `Self`.
  parse("", "enum E<E> { Leaf(Box<Self>), Holder { value: E } }");
  parse(
    "",
    "enum E<E> where E: PartialEq<Self> { Leaf(E), Plain { x: u8 } }",
  );
  parse("", "enum E<const E: usize> { Link { next: Box<Self> } }");
}
