use std::fmt::{self, Display, Formatter};

use xrf_report::Severity;

/// Config value that did not read as the game reads it, with its place, message and severity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigIssue {
  /// Path under `configs`, such as `misc\simulation.ltx`, several candidate paths joined by `or`, or the origin of a
  /// text.
  pub file: String,
  /// Section, or `None` for an issue of the whole file.
  pub section: Option<String>,
  /// Key, or `None` for an issue of the whole section.
  pub key: Option<String>,
  pub message: String,
  /// Whether the value is wrong, or valid but not supported by the game yet.
  pub severity: Severity,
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
