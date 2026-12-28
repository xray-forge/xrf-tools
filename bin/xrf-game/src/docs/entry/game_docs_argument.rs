use serde_json::Value;
use xrf_game_wire::GameAvailability;

use crate::docs::entry::game_docs_entry::GameDocsEntry;
use crate::docs::game_docs_schema::GameDocsSchema;
use crate::docs::game_docs_text::GameDocsText;

/// Argument of a console command or a read, from the JSON Schema of all its arguments.
pub(crate) struct GameDocsArgument<'a> {
  pub name: &'a str,
  pub schema: &'a Value,
  pub is_required: bool,
}

impl<'a> GameDocsArgument<'a> {
  /// Lists the arguments of `input`, required ones first.
  pub(crate) fn list(input: &'a Value) -> Vec<Self> {
    let required: Vec<&str> = input
      .get("required")
      .and_then(Value::as_array)
      .into_iter()
      .flatten()
      .filter_map(Value::as_str)
      .collect();
    let mut arguments: Vec<Self> = input
      .get("properties")
      .and_then(Value::as_object)
      .into_iter()
      .flatten()
      .map(|(name, schema)| Self {
        name,
        schema,
        is_required: required.contains(&name.as_str()),
      })
      .collect();

    arguments.sort_by_key(|argument| !argument.is_required);

    arguments
  }

  pub(crate) fn is_boolean(&self) -> bool {
    self.schema.get("type").and_then(Value::as_str) == Some("boolean")
  }

  /// Creates the entry of the argument, whose address starts with that of its `owner`.
  pub(crate) fn create_entry(&self, owner: &str) -> GameDocsEntry {
    let help: &str = self
      .schema
      .get("description")
      .and_then(Value::as_str)
      .unwrap_or_default();

    GameDocsEntry {
      name: String::from(self.name),
      id: format!("{owner}.{}", self.name),
      is_required: self.is_required,
      takes: Some(GameDocsSchema::describe(self.schema)),
      about: GameDocsText::format_about(help, GameAvailability::Release),
      ..GameDocsEntry::default()
    }
  }
}
