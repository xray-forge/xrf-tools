use serde::{Deserialize, Serialize};

/// Problem in a translations root that was opened anyway.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationFinding {
  pub rule: String,
  pub subject: Option<String>,
  pub message: String,
}

impl TranslationFinding {
  pub fn new(rule: impl Into<String>, subject: Option<String>, message: impl Into<String>) -> Self {
    Self {
      rule: rule.into(),
      subject,
      message: message.into(),
    }
  }
}
