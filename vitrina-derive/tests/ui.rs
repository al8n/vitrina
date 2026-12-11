//! The end-to-end suite: each pass case derives against the runtime and asserts what it gets in
//! `main`; each fail case pins the refusal, a `compile_error!` at the offending token, or rustc's
//! error on what the derive wrote.

#[test]
fn ui() {
  let cases = trybuild::TestCases::new();
  cases.pass("tests/ui/pass/*.rs");
  cases.compile_fail("tests/ui/fail/*.rs");
}
