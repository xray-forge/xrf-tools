use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The result a console line or an exposed command answers with when it succeeds: the lines the console shows, and
/// for a command that answers a typed value (`CommandAnswering`) that value, as its tool's structured content.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConsoleResult {
  /// The lines the console shows.
  pub lines: Vec<String>,
  /// The command's typed answer, by its declared answer's schema; none for a command answering lines alone.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub value: Option<Value>,
}
