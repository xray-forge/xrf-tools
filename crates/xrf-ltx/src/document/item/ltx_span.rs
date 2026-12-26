/// One-based position of a statement, as diagnostics report it.
///
/// Stored as `u32`, since a config tree holds hundreds of thousands of statements.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LtxSpan {
  pub line: u32,
  pub column: u32,
}

impl LtxSpan {
  pub(crate) fn new(line: u32, column: u32) -> Self {
    Self { line, column }
  }

  /// Returns the one-based line.
  pub fn get_line(self) -> usize {
    self.line as usize
  }

  /// Returns the one-based column.
  pub fn get_column(self) -> usize {
    self.column as usize
  }
}
