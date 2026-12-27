use std::ops::Bound;

use serde_json::{Map, Value, json};
use xrf_game_definition::{
  DefinitionBounds, DefinitionFieldSchema, DefinitionPresence, DefinitionSchema, DefinitionShape, DefinitionValueType,
};
use xrf_game_script::{GameFunctionDeclaration, GameFunctionKind, GameFunctionSubjectKind, GameFunctions};
use xrf_game_wire::{
  GameScriptDescription, GameScriptFunctionDescription, GameScriptFunctionKind, GameScriptParameterDescription,
  GameScriptSideDescription, GameScriptSubject,
};

/// Describes the native API of scripts from its functions' declarations.
pub(crate) struct GameScriptDescriber;

impl GameScriptDescriber {
  pub(crate) fn describe() -> GameScriptDescription {
    GameScriptDescription {
      api_version: String::from(GameFunctions::API_VERSION),
      simulation: GameScriptSideDescription {
        functions: GameFunctions::list().iter().map(Self::describe_function).collect(),
      },
    }
  }

  fn describe_function(function: &GameFunctionDeclaration) -> GameScriptFunctionDescription {
    GameScriptFunctionDescription {
      name: String::from(function.name),
      kind: match function.kind {
        GameFunctionKind::Condition => GameScriptFunctionKind::Condition,
        GameFunctionKind::Value(_) => GameScriptFunctionKind::Value,
        GameFunctionKind::Action => GameScriptFunctionKind::Action,
      },
      subject: match function.subject {
        GameFunctionSubjectKind::None => GameScriptSubject::None,
        GameFunctionSubjectKind::Entity => GameScriptSubject::Entity,
      },
      about: String::from(function.parameters.help),
      parameters: function
        .parameters
        .fields
        .iter()
        .map(Self::describe_parameter)
        .collect(),
      result: match function.kind {
        GameFunctionKind::Value(value) => Some(Self::create_value_schema(value, &DefinitionBounds::UNBOUNDED)),
        GameFunctionKind::Condition | GameFunctionKind::Action => None,
      },
    }
  }

  fn describe_parameter(field: &DefinitionFieldSchema) -> GameScriptParameterDescription {
    GameScriptParameterDescription {
      name: String::from(field.name),
      about: String::from(field.help),
      schema: Self::create_field_schema(field),
      unit: field.unit.map(String::from),
      default: match field.presence {
        DefinitionPresence::Default(text) => Some(String::from(text)),
        DefinitionPresence::Required | DefinitionPresence::Optional => None,
      },
      is_required: field.presence == DefinitionPresence::Required,
    }
  }

  /// Creates the JSON Schema of what `field` holds.
  pub(crate) fn create_field_schema(field: &DefinitionFieldSchema) -> Value {
    match field.shape {
      DefinitionShape::Value(value) => Self::create_value_schema(value, &field.bounds),
      DefinitionShape::List(value) => json!({
        "type": "array",
        "items": Self::create_value_schema(value, &field.bounds),
      }),
      DefinitionShape::Part(part) => Self::create_object_schema(part()),
      DefinitionShape::Records(record) => json!({
        "type": "array",
        "items": Self::create_object_schema(record()),
      }),
    }
  }

  fn create_object_schema(schema: &DefinitionSchema) -> Value {
    let properties: Map<String, Value> = schema
      .fields
      .iter()
      .map(|field| (String::from(field.name), Self::create_field_schema(field)))
      .collect();
    let required: Vec<&str> = schema
      .fields
      .iter()
      .filter(|field| field.presence == DefinitionPresence::Required)
      .map(|field| field.name)
      .collect();

    json!({
      "type": "object",
      "properties": properties,
      "required": required,
      "additionalProperties": false,
    })
  }

  /// Creates the JSON Schema of one `value`, with `bounds` on each of its numbers.
  fn create_value_schema(value: DefinitionValueType, bounds: &DefinitionBounds) -> Value {
    match value {
      DefinitionValueType::Number => Self::create_number_schema("number", bounds),
      DefinitionValueType::Whole => {
        let bounds: DefinitionBounds = match bounds.min {
          Bound::Unbounded => DefinitionBounds {
            min: Bound::Included(0.0),
            ..*bounds
          },
          Bound::Included(_) | Bound::Excluded(_) => *bounds,
        };

        Self::create_number_schema("integer", &bounds)
      }
      DefinitionValueType::Vector => json!({
        "type": "array",
        "items": Self::create_number_schema("number", bounds),
        "minItems": 3,
        "maxItems": 3,
      }),
      DefinitionValueType::Flag => json!({ "type": "boolean" }),
      DefinitionValueType::Text => json!({ "type": "string" }),
      DefinitionValueType::Choice(_) => json!({ "type": "string", "enum": Self::list_words(value) }),
      DefinitionValueType::NumberOrChoice(_) => json!({
        "anyOf": [
          Self::create_number_schema("number", bounds),
          { "type": "string", "enum": Self::list_words(value) },
        ],
      }),
      DefinitionValueType::Reference(kind) => json!({
        "type": "string",
        "description": format!("name of a definition of kind {kind}"),
      }),
    }
  }

  fn create_number_schema(name: &str, bounds: &DefinitionBounds) -> Value {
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
