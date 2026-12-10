use super::{__assert_optional, eq_ignore_ascii_case};

// The helpers are `const fn`s that a generated body calls in a `const fn` too.
const EQUAL: bool = eq_ignore_ascii_case(b"Member", b"MEMBER");
const DIFFERENT: bool = eq_ignore_ascii_case(b"Member", b"Admin");
const _: () = __assert_optional::<Option<u8>>();

#[cfg(any(feature = "std", feature = "alloc"))]
const _: () = super::__assert_sequence::<std::vec::Vec<u8>>();
#[cfg(feature = "smallvec_1")]
const _: () = super::__assert_sequence::<smallvec_1::SmallVec<[u8; 4]>>();
#[cfg(feature = "arrayvec_0_7")]
const _: () = super::__assert_sequence::<arrayvec_0_7::ArrayVec<u8, 4>>();

#[test]
fn the_const_forms_agree() {
  assert!(EQUAL);
  assert!(!DIFFERENT);
}

#[test]
fn equal_bytes_are_equal() {
  assert!(eq_ignore_ascii_case(b"member", b"member"));
  assert!(eq_ignore_ascii_case(b"", b""));
  assert!(eq_ignore_ascii_case(b"a_b-c 1", b"a_b-c 1"));
}

#[test]
fn ascii_case_is_folded_in_both_directions() {
  assert!(eq_ignore_ascii_case(b"member", b"MEMBER"));
  assert!(eq_ignore_ascii_case(b"MEMBER", b"member"));
  assert!(eq_ignore_ascii_case(b"UserPost", b"uSERpOST"));
  assert!(eq_ignore_ascii_case(b"@[`{", b"@[`{"));
}

#[test]
fn different_bytes_are_different() {
  assert!(!eq_ignore_ascii_case(b"member", b"memBer1"));
  assert!(!eq_ignore_ascii_case(b"member", b"membeR_"));
  assert!(!eq_ignore_ascii_case(b"a", b"b"));
  // The bytes next to the letters in ASCII are not folded into them.
  assert!(!eq_ignore_ascii_case(b"@", b"`"));
  assert!(!eq_ignore_ascii_case(b"[", b"{"));
}

#[test]
fn different_lengths_are_different() {
  assert!(!eq_ignore_ascii_case(b"member", b"members"));
  assert!(!eq_ignore_ascii_case(b"members", b"member"));
  assert!(!eq_ignore_ascii_case(b"", b"a"));
  assert!(!eq_ignore_ascii_case(b"a", b""));
}

#[test]
fn non_ascii_bytes_are_compared_exactly() {
  // `É` is `C3 89` and `é` is `C3 A9`: the same bytes up to case in Unicode, different here.
  assert!(eq_ignore_ascii_case("É".as_bytes(), "É".as_bytes()));
  assert!(!eq_ignore_ascii_case("É".as_bytes(), "é".as_bytes()));
  assert!(!eq_ignore_ascii_case("É".as_bytes(), b"e"));
  assert!(eq_ignore_ascii_case("caFÉ".as_bytes(), "CAFÉ".as_bytes()));
  assert!(!eq_ignore_ascii_case("cafÉ".as_bytes(), "CAFé".as_bytes()));
  // A byte with the high bit set is never an ASCII letter, whatever its low bits are.
  assert!(!eq_ignore_ascii_case(&[0xC1], &[0x41]));
  assert!(!eq_ignore_ascii_case(&[0xE1], &[0x61]));
}
