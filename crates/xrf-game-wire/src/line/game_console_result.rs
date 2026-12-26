use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Result of a console line or exposed command that succeeded: the console's lines and, when the command declares a
/// typed answer, its value. The bridge returns the value as the tool's structured content.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConsoleResult {
  /// Lines the console shows.
  pub lines: Vec<String>,
  /// Typed answer by the schema the command declares; `None` for a command that answers only lines.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub value: Option<Value>,
}
