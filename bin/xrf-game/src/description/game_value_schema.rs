use std::ops::Bound;

use serde_json::{Map, Value, json};
use xrf_game_definition::{DefinitionBounds, DefinitionNumberType, DefinitionValueType};

/// JSON Schema of the values that the game's description lists.
pub(crate) struct GameValueSchema;

impl GameValueSchema {
  /// Creates the JSON Schema of one `value`, with `bounds` on each of its numbers, unless it has its own.
  pub(crate) fn of_value(value: DefinitionValueType, bounds: &DefinitionBounds) -> Value {
    match value {
      DefinitionValueType::Number(number) => Self::of_stored_number(number, bounds),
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
      DefinitionValueType::Object => json!({ "type": "string", "format": "object" }),
      DefinitionValueType::Choice(_) => json!({ "type": "string", "enum": Self::list_words(value) }),
      DefinitionValueType::NumberOrChoice { number, bounds, .. } => json!({
        "anyOf": [
          Self::of_stored_number(number, &bounds),
          { "type": "string", "enum": Self::list_words(value) },
        ],
      }),
    }
  }

  /// Creates the JSON Schema of a number stored as `number`, within `bounds`. Of the range of its type, it says only
  /// that an unsigned one starts at 0.
  fn of_stored_number(number: DefinitionNumberType, bounds: &DefinitionBounds) -> Value {
    let min: Bound<f64> = match bounds.min {
      Bound::Unbounded if number.is_unsigned() => Bound::Included(0.0),
      min => min,
    };

    Self::of_number(
      if number.is_whole() { "integer" } else { "number" },
      &DefinitionBounds { min, ..*bounds },
    )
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
