use std::fmt::{self, Display, Formatter};

/// Difference between a directory and the files a command would generate there, with the file's path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GeneratedFileDrift {
  Missing(String),
  Outdated(String),
  /// Page the command does not generate, whoever wrote it.
  Unexpected(String),
}

impl Display for GeneratedFileDrift {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Missing(path) => write!(formatter, "missing: {path}"),
      Self::Outdated(path) => write!(formatter, "outdated: {path}"),
      Self::Unexpected(path) => write!(formatter, "unexpected: {path}"),
    }
  }
}
