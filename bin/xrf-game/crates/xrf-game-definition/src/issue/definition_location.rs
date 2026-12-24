use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

/// Where a definition file writes something.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DefinitionLocation {
  /// The file as its layer names it.
  pub file: Arc<str>,
  /// One-based.
  pub line: u32,
}

impl Display for DefinitionLocation {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}:{}", self.file, self.line)
  }
}
