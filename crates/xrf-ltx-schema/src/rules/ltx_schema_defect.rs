use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;

/// Declaration that cannot be used as it is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LtxSchemaDefect {
  /// Name of the schema, without the `$`.
  pub schema: String,
  /// Declaration at fault, named as a schema file writes it: a field, a pattern in quotes, `*`, `@value` or `@kind`.
  pub declaration: String,
  /// Keyword and word of the line below the field at fault, `None` when the declaration itself is.
  pub word: Option<(LtxSchemaKeyword, String)>,
  /// Whether it names a schema that the set does not have.
  pub is_unresolved: bool,
  pub message: String,
}

impl LtxSchemaDefect {
  /// Creates the defect of a whole `declaration` of `schema`.
  pub(crate) fn new(schema: &str, declaration: &str, message: impl Into<String>) -> Self {
    Self {
      schema: String::from(schema),
      declaration: String::from(declaration),
      word: None,
      is_unresolved: false,
      message: message.into(),
    }
  }

  /// Returns the declaration at fault as a file names its line: `action`, or `action.mapping.wait` for a word.
  pub(crate) fn get_line_name(&self) -> String {
    match &self.word {
      Some((keyword, word)) => format!("{}.{}.{word}", self.declaration, keyword.as_name()),
      None => self.declaration.clone(),
    }
  }
}
