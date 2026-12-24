/// Where one statement of a config is written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LtxSourceLocation {
  /// Engine identity of the config holding the statement.
  pub file: String,
  /// One-based line the statement was written on.
  pub line: u32,
}
