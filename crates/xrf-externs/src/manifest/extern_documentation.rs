use serde::{Deserialize, Serialize};

/// Optional documentation of an extern declaration.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct ExternDocumentation {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub returns: Option<String>,
}
