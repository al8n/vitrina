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
