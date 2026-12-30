use std::sync::Arc;

use crate::read::ltx_schema_issue::LtxSchemaIssue;
use crate::read::source::ltx_schema_line::LtxSchemaLine;

/// Schema as a file writes it.
#[derive(Clone, Debug)]
pub(crate) struct LtxSchemaSection {
  /// Name without the `$`.
  pub(crate) name: Arc<str>,
  pub(crate) path: Arc<str>,
  /// Line of the header.
  pub(crate) line: u32,
  /// Names of the parents, without the `$`.
  pub(crate) parents: Vec<String>,
  pub(crate) lines: Vec<LtxSchemaLine>,
}

impl LtxSchemaSection {
  /// Returns the line `name`, if the schema writes it itself.
  pub(crate) fn find_line(&self, name: &str) -> Option<&LtxSchemaLine> {
    self.lines.iter().find(|line| line.name == name)
  }

  /// Creates an issue of the whole schema.
  pub(crate) fn create_issue(&self, message: impl Into<String>) -> LtxSchemaIssue {
    LtxSchemaIssue {
      path: String::from(&*self.path),
      line: Some(self.line),
      schema: Some(String::from(&*self.name)),
      field: None,
      message: message.into(),
    }
  }
}
