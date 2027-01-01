//! The model as a downstream crate uses it across the crate boundary: a `match` on `ShapeWord`
//! with the wildcard arm its `#[non_exhaustive]` asks for, and `ShapeWord::WORDS`.

use vitrina_codegen::ShapeWord;

fn name(word: ShapeWord) -> &'static str {
  match word {
    ShapeWord::Optional => "an optional",
    ShapeWord::Seq => "a sequence",
    _ => "another shape",
  }
}

#[test]
fn downstream_crate_matches_non_exhaustive_shape_words() {
  assert_eq!(name(ShapeWord::Optional), "an optional");
  assert_eq!(name(ShapeWord::Seq), "a sequence");
  assert_eq!(name(ShapeWord::Map), "another shape");
  assert_eq!(name(ShapeWord::Set), "another shape");
  assert_eq!(name(ShapeWord::OptionalSeq), "another shape");
  assert_eq!(name(ShapeWord::OptionalMap), "another shape");
  assert_eq!(name(ShapeWord::OptionalSet), "another shape");
  assert_eq!(
    ShapeWord::WORDS,
    [
      ShapeWord::Optional,
      ShapeWord::Seq,
      ShapeWord::Map,
      ShapeWord::Set,
      ShapeWord::OptionalSeq,
      ShapeWord::OptionalMap,
      ShapeWord::OptionalSet,
    ]
  );
}
