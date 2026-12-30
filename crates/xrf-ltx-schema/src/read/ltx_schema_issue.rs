use std::fmt::{self, Display, Formatter};

/// Problem in a schema file.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LtxSchemaIssue {
  pub path: String,
  pub line: u32,
  /// Name of the schema, without the `$`; `None` for an issue of the whole file.
  pub schema: Option<String>,
  /// Name of the line inside the schema, such as `rate.description`; `None` for an issue of the whole schema.
  pub field: Option<String>,
  pub message: String,
}

impl Display for LtxSchemaIssue {
  /// Writes the issue as a compiler does: `file:line: [$schema] field: message`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}:{}: ", self.path, self.line)?;

    if let Some(schema) = &self.schema {
      write!(formatter, "[${schema}] ")?;
    }

    if let Some(field) = &self.field {
      write!(formatter, "{field}: ")?;
    }

    formatter.write_str(&self.message)
  }
}
