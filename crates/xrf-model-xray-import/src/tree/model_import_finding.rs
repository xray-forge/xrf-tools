use std::fmt::{Display, Formatter, Result as FormatResult};

use serde::Serialize;

/// Model or motion bank that was not imported, or directory that was not read, and why.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelImportFinding {
  pub source: String,
  pub message: String,
}

impl ModelImportFinding {
  /// Creates the finding about `source`, a path as reports name it.
  pub fn new(source: String, message: String) -> Self {
    Self { source, message }
  }
}

impl Display for ModelImportFinding {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    write!(formatter, "{}: {}", self.source, self.message)
  }
}
