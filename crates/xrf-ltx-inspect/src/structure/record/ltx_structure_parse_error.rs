use serde::Serialize;

/// Syntax error that kept a config from parsing.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxStructureParseError {
  /// One-based line of the statement that does not parse.
  pub line: u32,
  /// One-based column of that statement.
  pub column: u32,
  pub message: String,
}

impl LtxStructureParseError {
  /// Creates the record from an `XrfError::Syntax` position, saturating at `u32::MAX`.
  pub(crate) fn new(line: usize, column: usize, message: String) -> Self {
    Self {
      column: u32::try_from(column).unwrap_or(u32::MAX),
      line: u32::try_from(line).unwrap_or(u32::MAX),
      message,
    }
  }
}
