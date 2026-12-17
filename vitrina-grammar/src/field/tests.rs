use syn::DeriveInput;

use crate::{
  item,
  spans::{SpanMap, TargetKey},
};

#[test]
fn repeated_field_bound_predicates_keep_their_originating_word_spans() {
  let input: DeriveInput = syn::parse_str(
    r#"struct S<T> { #[view(skip, bound = T: Clone, r#bound = "T: Copy, T: Send")] value: T }"#,
  )
  .unwrap();
  let mut spans = SpanMap::new(input.ident.span());
  item::parse_input(&input, &mut spans).unwrap();
  for (index, expected) in ["bound", "r#bound", "r#bound"].into_iter().enumerate() {
    let span = spans
      .lookup(TargetKey::Field(0), "bound", index, None)
      .unwrap();
    assert_eq!(span.source_text().as_deref(), Some(expected));
  }
}

#[test]
fn table_rows_spelled_like_a_family_keep_spans_of_their_own() {
  // `get` and `with` are families and rows of the `map` table: each keeps its own span, and the
  // append builder's is the one its refusal names, under the table's word.
  let input: DeriveInput = syn::parse_str(
    "struct S { #[view(get, with, map(item = score, get, with))] scores: HashMap<String, u32> }",
  )
  .unwrap();
  let mut spans = SpanMap::new(input.ident.span());
  item::parse_input(&input, &mut spans).unwrap();
  let field = TargetKey::Field(0);
  let column = |word, option| spans.lookup(field, word, 0, option).unwrap().start().column;
  assert!(column("get", None) < column("map::get", None));
  assert!(column("with", None) < column("map::with", None));
  assert_eq!(column("map", Some("with")), column("map::with", None));
  assert!(column("map", None) < column("map::get", None));
}
