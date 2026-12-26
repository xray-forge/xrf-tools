use serde::{Deserialize, Serialize};

/// Typed parameter of a callable extern.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct ExternParameter {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub doc: Option<String>,
  pub name: String,
  /// `Some(true)` for an optional parameter and absent otherwise, as in the tracked file.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub optional: Option<bool>,
  #[serde(rename = "type")]
  pub type_name: String,
}

impl ExternParameter {
  /// Returns whether a caller may leave the parameter out.
  pub fn is_optional(&self) -> bool {
    self.optional.is_some_and(|optional| optional)
  }

  /// Returns the parameter as a TypeScript signature writes it: `name?: Type`.
  pub fn get_contract(&self) -> String {
    format!(
      "{}{}: {}",
      self.name,
      if self.is_optional() { "?" } else { "" },
      self.type_name
    )
  }
}
