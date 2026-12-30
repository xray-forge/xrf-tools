use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

/// Line of a definition file.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DefinitionLocation {
  /// Path of the file as its layer names it.
  pub file: Arc<str>,
  /// One-based line number.
  pub line: u32,
}

impl Display for DefinitionLocation {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}:{}", self.file, self.line)
  }
}
