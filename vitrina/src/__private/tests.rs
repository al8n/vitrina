use super::{__assert_optional, Cow, cow_as_str, eq_ignore_ascii_case, into_owned_str};

// The helpers are `const fn`s that a generated body calls in a `const fn` too. A constant that
// fails to hold is a compile error.
static BORROWED: Cow<'static, str> = Cow::<'static, str>::from_ref("bad");

const _: () = {
  assert!(eq_ignore_ascii_case(b"Member", b"MEMBER"));
  assert!(!eq_ignore_ascii_case(b"Member", b"Admin"));
  assert!(cow_as_str(&BORROWED).len() == 3);
};
const _: () = __assert_optional::<Option<u8>>();

#[cfg(any(feature = "std", feature = "alloc"))]
const _: () = super::__assert_sequence::<std::vec::Vec<u8>>();
#[cfg(feature = "smallvec_1")]
const _: () = super::__assert_sequence::<smallvec_1::SmallVec<[u8; 4]>>();
#[cfg(feature = "arrayvec_0_7")]
const _: () = super::__assert_sequence::<arrayvec_0_7::ArrayVec<u8, 4>>();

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

struct Buf {
  bytes: [u8; 160],
  len: usize,
}

impl Buf {
  fn new() -> Self {
    Self {
      bytes: [0; 160],
      len: 0,
    }
  }

  fn as_str(&self) -> &str {
    core::str::from_utf8(&self.bytes[..self.len]).unwrap()
  }
}

impl core::fmt::Write for Buf {
  fn write_str(&mut self, s: &str) -> core::fmt::Result {
    let end = self.len + s.len();
    self.bytes[self.len..end].copy_from_slice(s.as_bytes());
    self.len = end;
    Ok(())
  }
}

struct DisplayError<'a> {
  ty: &'a str,
  input: &'a str,
  expected: &'a [&'a str],
}

impl core::fmt::Display for DisplayError<'_> {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    super::fmt_parse_error(f, self.ty, self.input, self.expected)
  }
}

#[test]
fn parse_error_formatting_and_truncation() {
  use core::fmt::Write as _;

  let mut buf = Buf::new();
  write!(
    buf,
    "{}",
    DisplayError {
      ty: "Role",
      input: "memmber",
      expected: &["MEMBER", "USER_POST"],
    }
  )
  .unwrap();
  assert_eq!(
    buf.as_str(),
    "invalid Role \"memmber\": expected one of MEMBER, USER_POST"
  );

  // 64 ASCII bytes fit without truncation; 65 bytes truncate at 64 with `…`.
  let exact_bytes = [b'a'; 64];
  let exact = core::str::from_utf8(&exact_bytes).unwrap();
  let mut buf = Buf::new();
  write!(
    buf,
    "{}",
    DisplayError {
      ty: "Role",
      input: exact,
      expected: &["A"],
    }
  )
  .unwrap();
  assert!(buf.as_str().starts_with("invalid Role \"aaaa"));
  assert!(buf.as_str().ends_with("\": expected one of A"));
  assert!(!buf.as_str().contains('\u{2026}'));

  let mut long_bytes = [b'a'; 65];
  long_bytes[64] = b'X';
  let long = core::str::from_utf8(&long_bytes).unwrap();
  let mut buf = Buf::new();
  write!(
    buf,
    "{}",
    DisplayError {
      ty: "Role",
      input: long,
      expected: &["A"],
    }
  )
  .unwrap();
  assert!(buf.as_str().ends_with("\u{2026}\": expected one of A"));
  assert!(!buf.as_str().contains('X'));

  // A 2-byte UTF-8 character (`é` = C3 A9) straddling byte 64 backs off to byte 63.
  let mut boundary_bytes = [b'a'; 66];
  boundary_bytes[63] = 0xC3;
  boundary_bytes[64] = 0xA9;
  boundary_bytes[65] = b'Z';
  let boundary = core::str::from_utf8(&boundary_bytes).unwrap();
  let mut buf = Buf::new();
  write!(
    buf,
    "{}",
    DisplayError {
      ty: "Role",
      input: boundary,
      expected: &[],
    }
  )
  .unwrap();
  assert!(buf.as_str().ends_with("a\u{2026}\""));
  assert!(!buf.as_str().contains('\u{00E9}'));
}

#[test]
fn into_owned_str_respects_alloc_tier() {
  let local = *b"bad";
  let text = core::str::from_utf8(&local).unwrap();
  let owned = into_owned_str(Cow::<'_, str>::from_ref(text));
  #[cfg(any(feature = "std", feature = "alloc"))]
  assert_eq!(cow_as_str(&owned), "bad");
  #[cfg(not(any(feature = "std", feature = "alloc")))]
  assert_eq!(cow_as_str(&owned), "");
}
