use std::ops::Bound;

use serde_json::{Map, Value, json};
use xrf_game_definition::{DefinitionBounds, DefinitionValueType};

/// JSON Schema of the values that the game's description lists.
pub(crate) struct GameValueSchema;

impl GameValueSchema {
  /// Creates the JSON Schema of one `value`, with `bounds` on each of its numbers.
  pub(crate) fn of_value(value: DefinitionValueType, bounds: &DefinitionBounds) -> Value {
    match value {
      DefinitionValueType::Number => Self::of_number("number", bounds),
      DefinitionValueType::Whole => {
        let bounds: DefinitionBounds = match bounds.min {
          Bound::Unbounded => DefinitionBounds {
            min: Bound::Included(0.0),
            ..*bounds
          },
          Bound::Included(_) | Bound::Excluded(_) => *bounds,
        };

        Self::of_number("integer", &bounds)
      }
      DefinitionValueType::Integer => Self::of_number("integer", bounds),
      DefinitionValueType::Vector => json!({
        "type": "array",
        "items": Self::of_number("number", bounds),
        "minItems": 3,
        "maxItems": 3,
      }),
      DefinitionValueType::Flag => json!({ "type": "boolean" }),
      // The words of an open choice stand beside its schema, which takes any name.
      DefinitionValueType::Text | DefinitionValueType::Reference(_) | DefinitionValueType::OpenChoice(_) => {
        json!({ "type": "string" })
      }
      // Not formats that JSON Schema names, which it allows: a tool offers its own editor by them.
      DefinitionValueType::Condition => json!({ "type": "string", "format": "condition" }),
      DefinitionValueType::Entity => json!({ "type": "string", "format": "entity" }),
      DefinitionValueType::Choice(_) => json!({ "type": "string", "enum": Self::list_words(value) }),
      DefinitionValueType::NumberOrChoice(_) => json!({
        "anyOf": [
          Self::of_number("number", bounds),
          { "type": "string", "enum": Self::list_words(value) },
        ],
      }),
    }
  }

  /// Creates the JSON Schema of a number of the type `name`, `number` or `integer`, within `bounds`.
  pub(crate) fn of_number(name: &str, bounds: &DefinitionBounds) -> Value {
    let mut schema: Map<String, Value> = Map::from_iter([(String::from("type"), Value::from(name))]);
    let ends = [
      (bounds.min, "minimum", "exclusiveMinimum"),
      (bounds.max, "maximum", "exclusiveMaximum"),
    ];

    for (end, included, excluded) in ends {
      match end {
        Bound::Included(end) => schema.insert(String::from(included), Value::from(end)),
        Bound::Excluded(end) => schema.insert(String::from(excluded), Value::from(end)),
        Bound::Unbounded => None,
      };
    }

    Value::Object(schema)
  }

  fn list_words(value: DefinitionValueType) -> Vec<&'static str> {
    value.get_choices().iter().map(|choice| choice.name).collect()
  }
}
