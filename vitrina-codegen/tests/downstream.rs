//! The model as a crate written against 0.1.0 uses it, across the crate boundary: a `match` on
//! `ShapeWord` with the wildcard arm its `#[non_exhaustive]` asks for, and `ShapeWord::ALL`
//! destructured as the two-word array it was, which compiles with a deprecation warning.

use vitrina_codegen::ShapeWord;

fn name(word: ShapeWord) -> &'static str {
  match word {
    ShapeWord::Option => "an option",
    ShapeWord::Vec => "a list",
    _ => "another shape",
  }
}

#[allow(deprecated)]
fn both() -> (ShapeWord, ShapeWord) {
  let [a, b] = ShapeWord::ALL;
  (a, b)
}

#[allow(deprecated)]
fn count() -> usize {
  let all: [ShapeWord; 2] = ShapeWord::ALL;
  all.len()
}

#[test]
fn a_crate_of_0_1_0_compiles_against_the_grown_shape_words() {
  assert_eq!(both(), (ShapeWord::Option, ShapeWord::Vec));
  assert_eq!(count(), 2);
  assert_eq!(name(ShapeWord::Vec), "a list");
  assert_eq!(name(ShapeWord::Map), "another shape");
  assert_eq!(name(ShapeWord::Members), "another shape");
  assert_eq!(name(ShapeWord::OptionVec), "another shape");
  assert_eq!(name(ShapeWord::OptionMap), "another shape");
  assert_eq!(name(ShapeWord::OptionMembers), "another shape");
  assert_eq!(
    ShapeWord::WORDS,
    [
      ShapeWord::Option,
      ShapeWord::Vec,
      ShapeWord::Map,
      ShapeWord::Members,
      ShapeWord::OptionVec,
      ShapeWord::OptionMap,
      ShapeWord::OptionMembers,
    ]
  );
}
