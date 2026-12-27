use serde_json::Value;
use xrf_game_wire::{GameDefinitionKindDescription, GameDefinitionPartDescription, GameValueDescription};

use crate::docs::game_docs_schema::GameDocsSchema;

/// Text shared by a kind's page and its template.
pub(crate) struct GameDefinitionText;

impl GameDefinitionText {
  /// Returns the part of `kind` that `name`, its first path, names.
  pub(crate) fn find_part<'k>(
    kind: &'k GameDefinitionKindDescription,
    name: &str,
  ) -> Option<&'k GameDefinitionPartDescription> {
    kind.parts.iter().find(|part| Self::get_name(part) == name)
  }

  /// Returns the path that names `part`, empty for the definition itself.
  pub(crate) fn get_name(part: &GameDefinitionPartDescription) -> &str {
    part.paths.first().map_or("", String::as_str)
  }

  /// Returns whether `value` is one of its words and nothing else.
  pub(crate) fn is_word(value: &GameValueDescription) -> bool {
    value.schema.get("enum").is_some()
  }

  /// Describes `value` as a file writes it: `number from 0 to 1, in metres`.
  pub(crate) fn describe_value(value: &GameValueDescription) -> String {
    let GameValueDescription {
      schema,
      unit,
      reference,
      words,
    } = value;

    if let Some(kind) = reference {
      return format!("name of {kind}");
    }

    if Self::is_word(value) {
      return String::from("one word");
    }

    let alternatives: Option<&Vec<Value>> = schema.get("anyOf").and_then(Value::as_array);
    let schema: &Value = alternatives.and_then(|schemas| schemas.first()).unwrap_or(schema);
    let mut text: String = match schema.get("items") {
      Some(items) => match GameDocsSchema::describe_bounds(items).as_str() {
        "" => String::from("three numbers split by commas"),
        bounds => format!("three numbers split by commas, each{bounds}"),
      },
      None => GameDocsSchema::describe(schema),
    };

    if let Some(unit) = unit {
      text.push_str(&format!(", in {unit}"));
    }

    for word in words {
      text.push_str(&format!(", or {}", word.name));
    }

    text
  }
}
