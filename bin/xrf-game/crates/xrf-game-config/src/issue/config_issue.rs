use std::fmt::{self, Display, Formatter};

/// Config value that did not read as the game reads it: location (file, section, key) and message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigIssue {
  /// Path under `configs`, such as `misc\simulation.ltx`, the places a config was looked for joined by `or`, or the
  /// text's origin.
  pub file: String,
  /// Section; `None` for a file issue.
  pub section: Option<String>,
  /// Key; `None` for a section issue.
  pub key: Option<String>,
  pub message: String,
}

impl Display for ConfigIssue {
  /// Formats `file [section] key: message`, omitting absent parts.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}", self.file)?;

    if let Some(section) = &self.section {
      write!(formatter, " [{section}]")?;
    }

    if let Some(key) = &self.key {
      write!(formatter, " {key}")?;
    }

    write!(formatter, ": {}", self.message)
  }
}
