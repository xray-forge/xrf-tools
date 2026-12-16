use serde_json::{Map, Value};

use crate::bridge::game_failure::GameFailure;

/// The arguments a tool call carries, held to the names its schema lists before anything reads their values.
pub(crate) struct McpArguments;

impl McpArguments {
  /// Refuses non-object `arguments` or names not in tool `name`'s `schema`, listing the valid ones, so misspelt
  /// arguments never silently take defaults.
  pub(crate) fn check_names(name: &str, schema: &Value, arguments: &Value) -> Result<(), GameFailure> {
    let known: Vec<&str> = schema["properties"]
      .as_object()
      .map(|properties| properties.keys().map(String::as_str).collect())
      .unwrap_or_default();
    let given: &Map<String, Value> = arguments
      .as_object()
      .ok_or_else(|| GameFailure::refused(format!("{name}'s arguments must be an object")))?;
    let unknown: Vec<&str> = given
      .keys()
      .map(String::as_str)
      .filter(|given| !known.contains(given))
      .collect();

    if unknown.is_empty() {
      return Ok(());
    }

    let taken: String = match known.is_empty() {
      true => String::from("it takes none"),
      false => format!("it takes {}", known.join(", ")),
    };

    Err(GameFailure::refused(format!(
      "{name} takes no argument {}; {taken}",
      unknown.join(", ")
    )))
  }
}
