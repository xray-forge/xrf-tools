use std::fmt::{Display, Formatter};

/// Location of an extern declaration in its TypeScript source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternSourceLocation {
  pub column: usize,
  pub line: usize,
  /// Last line of the declaration, inclusive.
  pub end_line: usize,
  pub path: String,
}

/// Writes `path:line:column`.
impl Display for ExternSourceLocation {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    write!(formatter, "{}:{}:{}", self.path, self.line, self.column)
  }
}
