/// Console answer to a line: lines to show, and whether it failed, which the bridge reports as an error.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsoleAnswer {
  pub lines: Vec<String>,
  pub is_failed: bool,
}

impl ConsoleAnswer {
  /// Creates a successful answer with `lines`.
  pub fn succeed(lines: Vec<String>) -> Self {
    Self {
      lines,
      is_failed: false,
    }
  }

  /// Creates a failed answer with `reason`.
  pub fn fail(reason: impl Into<String>) -> Self {
    Self {
      lines: vec![reason.into()],
      is_failed: true,
    }
  }
}
