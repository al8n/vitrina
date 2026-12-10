#[test]
fn the_runtime_links() {
  use vitrina as _;
}

#[cfg(feature = "derive")]
#[test]
fn the_derive_is_re_exported_and_expands_to_nothing() {
  #[allow(dead_code)]
  #[derive(vitrina::Vitrina)]
  struct Point {
    #[vitrina(skip)]
    x: u32,
  }
}
