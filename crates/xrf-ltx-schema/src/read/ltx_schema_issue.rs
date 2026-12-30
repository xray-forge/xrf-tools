use std::fmt::{self, Display, Formatter};

/// Problem in a schema file.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LtxSchemaIssue {
  pub path: String,
  /// Line at fault, `None` when the file cannot be read.
  pub line: Option<u32>,
  /// Name of the schema, without the `$`; `None` for an issue of the whole file.
  pub schema: Option<String>,
  /// Name of the line inside the schema, such as `rate.description`; `None` for an issue of the whole schema.
  pub field: Option<String>,
  pub message: String,
}

impl LtxSchemaIssue {
  /// Returns where the issue is: `file:line`, or the file alone when it cannot be read.
  pub fn describe_place(&self) -> String {
    match self.line {
      Some(line) => format!("{}:{line}", self.path),
      None => self.path.clone(),
    }
  }

  /// Returns the issue without its place: `[$schema] field: message`, absent parts left out.
  pub fn describe(&self) -> String {
    let mut text: String = String::new();

    if let Some(schema) = &self.schema {
      text.push_str(&format!("[${schema}] "));
    }

    if let Some(field) = &self.field {
      text.push_str(&format!("{field}: "));
    }

    text.push_str(&self.message);

    text
  }
}

impl Display for LtxSchemaIssue {
  /// Writes the issue as a compiler does: `file:line: [$schema] field: message`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}: {}", self.describe_place(), self.describe())
  }
}
