use regex::{Error as RegexError, Regex};

use crate::model::ltx_schema_field::LtxSchemaField;

/// Fields whose names match a regular expression.
#[derive(Clone, Debug)]
pub struct LtxSchemaPattern {
  /// Expression as a schema file writes it, in its quotes.
  name: String,
  regex: Regex,
  pub field: LtxSchemaField,
}

impl PartialEq for LtxSchemaPattern {
  /// Compares the expressions as written, since a compiled one has no equality.
  fn eq(&self, other: &Self) -> bool {
    self.name == other.name && self.field == other.field
  }
}

impl LtxSchemaPattern {
  /// Creates the pattern of the fields whose whole names match `text`.
  ///
  /// # Errors
  ///
  /// Returns the reason `text` is no regular expression.
  pub fn new(text: &str, field: LtxSchemaField) -> Result<Self, RegexError> {
    // Compiled by itself first, so an error shows the text as it is written.
    Regex::new(text)?;

    Ok(Self {
      name: format!("\"{text}\""),
      regex: Regex::new(&format!("^(?:{text})$"))?,
      field,
    })
  }

  /// Returns the expression as a schema file writes it, in its quotes.
  pub fn get_name(&self) -> &str {
    &self.name
  }

  /// Returns whether the whole of `name` matches.
  pub fn is_match(&self, name: &str) -> bool {
    self.regex.is_match(name)
  }
}
