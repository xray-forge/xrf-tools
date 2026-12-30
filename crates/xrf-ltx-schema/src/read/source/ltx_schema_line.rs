use std::sync::Arc;

use crate::model::ltx_schema::LtxSchema;
use crate::read::ltx_schema_issue::LtxSchemaIssue;

/// Line of a schema: the name before `=` and the text after it.
#[derive(Clone, Debug)]
pub(crate) struct LtxSchemaLine {
  /// Name of the schema that writes it, without the `$`.
  pub(crate) schema: Arc<str>,
  pub(crate) path: Arc<str>,
  pub(crate) name: String,
  pub(crate) text: String,
  pub(crate) line: u32,
  /// Whether the schema writes a line of this name again, so which of them is meant is unknown.
  pub(crate) is_repeated: bool,
}

impl LtxSchemaLine {
  /// Creates an issue of the line.
  pub(crate) fn create_issue(&self, message: impl Into<String>) -> LtxSchemaIssue {
    LtxSchemaIssue {
      path: String::from(&*self.path),
      line: Some(self.line),
      schema: Some(String::from(&*self.schema)),
      field: Some(self.name.clone()),
      message: message.into(),
    }
  }

  /// Returns whether the line is about its schema alone, so no schema inherits it.
  pub(crate) fn is_of_schema(&self) -> bool {
    self.name.starts_with('@') || self.name == LtxSchema::REST
  }

  /// Splits the name into the field and the keyword below it: `rate.description` into `rate` and `description`. A name
  /// in quotes is a pattern, and keeps its dots.
  pub(crate) fn split_name(&self) -> (&str, Option<&str>) {
    if let Some(end) = self.name.strip_prefix('"').and_then(|rest| rest.find('"')) {
      let (pattern, rest) = self.name.split_at(end + 2);

      return match rest.strip_prefix('.') {
        Some(rest) => (pattern, Some(rest)),
        None => (&self.name, None),
      };
    }

    self
      .name
      .split_once('.')
      .map_or((self.name.as_str(), None), |(field, rest)| (field, Some(rest)))
  }

  /// Returns the text as a description: without the quotes around it, and with any inside it.
  ///
  /// # Errors
  ///
  /// Returns the reason the text is not whole.
  pub(crate) fn read_description(&self) -> Result<String, String> {
    match self.text.strip_prefix('"') {
      None => Ok(self.text.clone()),
      Some(text) => text
        .strip_suffix('"')
        .map(String::from)
        .ok_or_else(|| String::from("has no closing quote: a ';' after the line's first quoted text starts a comment")),
    }
  }
}
