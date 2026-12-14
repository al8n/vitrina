//! The end-to-end suite: each pass case derives against the runtime and asserts what it gets in
//! `main`; each fail case pins the refusal, a `compile_error!` at the offending token, or rustc's
//! error on what the derive wrote.

#[test]
fn ui() {
  let cases = trybuild::TestCases::new();
  cases.pass("tests/ui/pass/*.rs");
  // `coverage.yml` runs `cargo llvm-cov` on nightly, whose rustc trait diagnostics drift from
  // stable's pinned `.stderr` snapshots; run a refusal emitted by `vitrina` itself there so the
  // derive's error arm is still covered, and run the full snapshot set everywhere else.
  if std::env::var_os("CARGO_LLVM_COV").is_some() {
    cases.compile_fail("tests/ui/fail/reserved_prefix.rs");
  } else {
    cases.compile_fail("tests/ui/fail/*.rs");
  }
}
