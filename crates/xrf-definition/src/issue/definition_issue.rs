use std::fmt::{self, Display, Formatter};

use xrf_report::Severity;

use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;

/// Problem in definition files.
///
/// A failure means the definitions cannot be used. A warning marks something nothing reads or that changes nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionIssue {
  pub location: DefinitionLocation,
  /// Definition the issue is in; `None` for a file that does not parse.
  pub key: Option<DefinitionKey>,
  /// Path of the field inside the definition, such as `fire.rate`; `None` for an issue of the whole definition.
  pub field: Option<String>,
  pub message: String,
  pub severity: Severity,
}

impl DefinitionIssue {
  /// Creates a failure of the file at `location`, outside any definition.
  pub fn of_file(location: DefinitionLocation, message: impl Into<String>) -> Self {
    Self {
      location,
      key: None,
      field: None,
      message: message.into(),
      severity: Severity::Failure,
    }
  }

  /// Creates a failure of the definition `key`.
  pub fn of_definition(location: &DefinitionLocation, key: &DefinitionKey, message: impl Into<String>) -> Self {
    Self {
      key: Some(key.clone()),
      ..Self::of_file(location.clone(), message)
    }
  }

  /// Creates a failure of the field at `path` of the definition `key`.
  pub fn of_field(location: &DefinitionLocation, key: &DefinitionKey, path: &str, message: impl Into<String>) -> Self {
    Self {
      field: Some(String::from(path)),
      ..Self::of_definition(location, key, message)
    }
  }

  /// Returns whether it keeps the definitions from being used.
  pub fn is_failure(&self) -> bool {
    self.severity == Severity::Failure
  }

  /// Turns the issue into a warning.
  pub fn into_warning(self) -> Self {
    Self {
      severity: Severity::Warning,
      ..self
    }
  }

  /// Returns the issue without its location: `[weapon.wpn_ak74] fire.rate: message`, absent parts left out.
  pub fn describe(&self) -> String {
    let mut text: String = String::new();

    if let Some(key) = &self.key {
      text.push_str(&format!("[{key}]"));
      text.push_str(if self.field.is_some() { " " } else { ": " });
    }

    if let Some(field) = &self.field {
      text.push_str(&format!("{field}: "));
    }

    text.push_str(&self.message);

    text
  }
}

impl Display for DefinitionIssue {
  /// Writes the issue as a compiler does: `file:line: severity: [kind.name] field: message`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}: {}: {}", self.location, self.severity, self.describe())
  }
}
