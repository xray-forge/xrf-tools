use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Parameter of a script function.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptParameterDescription {
  /// Name of the parameter (`velocity`).
  pub name: String,
  /// Meaning of the parameter.
  pub about: String,
  /// JSON Schema of its value, with its bounds.
  pub schema: Value,
  /// Unit of its numbers (`metres a second`); null when they have none.
  pub unit: Option<String>,
  /// Value used when it is left out, as a definition writes it; null when it has none.
  pub default: Option<String>,
  /// Whether a call must give it.
  #[serde(rename = "required")]
  pub is_required: bool,
}
