#[test]
fn enum_derive_diagnostics() {
  let tests = trybuild::TestCases::new();

  tests.pass("tests/ui/pass.rs");
  tests.pass("tests/ui/raw_identifier.rs");
  tests.compile_fail("tests/ui/fail/*.rs");
}
