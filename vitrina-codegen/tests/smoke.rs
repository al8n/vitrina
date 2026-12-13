#[test]
fn the_codegen_links() {
  use vitrina_codegen as _;
}

#[cfg(feature = "debug")]
#[test]
fn prettyplease_is_wired() {
  let file: syn::File = syn::parse_str("fn f(){}").unwrap();
  assert!(prettyplease::unparse(&file).contains("fn f()"));
}
