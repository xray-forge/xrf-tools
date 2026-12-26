use std::fmt::{Display, Formatter, Result as FormatResult};

/// Note on something in a config section that an import did not carry over.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionImportNote {
  pub section: String,
  /// Key the note is about; `None` for the whole section.
  pub key: Option<String>,
  pub message: String,
}

impl DefinitionImportNote {
  /// Creates a note on `key` of `section`.
  pub(crate) fn of_key(section: &str, key: &str, message: impl Into<String>) -> Self {
    Self {
      section: String::from(section),
      key: Some(String::from(key)),
      message: message.into(),
    }
  }

  /// Creates a note on `section` as a whole.
  pub(crate) fn of_section(section: &str, message: &str) -> Self {
    Self {
      section: String::from(section),
      key: None,
      message: String::from(message),
    }
  }
}

impl Display for DefinitionImportNote {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    match &self.key {
      Some(key) => write!(formatter, "[{}] {key}: {}", self.section, self.message),
      None => write!(formatter, "[{}]: {}", self.section, self.message),
    }
  }
}
