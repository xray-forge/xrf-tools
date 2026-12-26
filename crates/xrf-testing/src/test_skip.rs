use std::fmt::Display;

/// Report of a test that returns early because the host lacks a device, capability or privilege it needs. It goes to
/// stderr, which the harness shows with `--nocapture` or when the test fails.
pub struct TestSkip;

impl TestSkip {
  /// Prints why the test skips; the caller then returns.
  #[expect(
    clippy::print_stderr,
    reason = "a skip's note is test output, which the test harness captures from stderr"
  )]
  pub fn report(reason: impl Display) {
    eprintln!("Skipped: {reason}");
  }
}
