use serde_json::{Value, json};
use xrf_game_definition::DefinitionBounds;
use xrf_game_wire::{
  GameDefinitionKindDescription, GameDefinitionPartDescription, GameFieldDescription, GameFieldShape,
  GameValueDescription, GameWordDescription,
};
use xrf_ltx_schema::{
  LtxSchemaBounds, LtxSchemaField, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaSet, LtxSchemaType,
};

use crate::description::game_ltx_schema_part::GameLtxSchemaPart;
use crate::description::game_value_schema::GameValueSchema;

/// Describes kinds of definition from LTX schemas, those whose fields are declared by name.
pub(crate) struct GameLtxSchemaDescriber;

impl GameLtxSchemaDescriber {
  /// Describes each kind that `schemas` govern.
  pub(crate) fn describe(schemas: &LtxSchemaSet) -> Vec<GameDefinitionKindDescription> {
    schemas
      .list_kinds()
      .map(|(kind, _)| Self::describe_kind(schemas, kind))
      .collect()
  }

  fn describe_kind(schemas: &LtxSchemaSet, kind: &str) -> GameDefinitionKindDescription {
    let parts: Vec<GameLtxSchemaPart<'_>> = GameLtxSchemaPart::list(schemas, kind);

    GameDefinitionKindDescription {
      name: String::from(kind),
      parts: parts
        .iter()
        .map(|part| GameDefinitionPartDescription {
          paths: part.paths.clone(),
          container: part.container,
          about: part.schema.description.clone(),
          fields: part
            .schema
            .fields
            .iter()
            .map(|(name, field)| GameFieldDescription {
              name: String::from(name),
              about: field.description.clone(),
              shape: Self::describe_shape(schemas, field, &parts),
              default: match &field.presence {
                LtxSchemaPresence::Default(value) => Some(value.to_string()),
                LtxSchemaPresence::Required | LtxSchemaPresence::Optional => None,
              },
              is_required: field.presence == LtxSchemaPresence::Required,
            })
            .collect(),
          variants: None,
        })
        .collect(),
    }
  }

  /// Describes what `field` holds, naming the part it holds as `parts` do.
  fn describe_shape(schemas: &LtxSchemaSet, field: &LtxSchemaField, parts: &[GameLtxSchemaPart<'_>]) -> GameFieldShape {
    let describe_value = |value: &LtxSchemaType| Self::describe_value(schemas, value, field);

    match &field.value {
      LtxSchemaType::Schema(part) => GameFieldShape::Part {
        part: GameLtxSchemaPart::find_path(parts, part),
        is_optional: field.presence == LtxSchemaPresence::Optional,
      },
      LtxSchemaType::List { items, .. } => match &**items {
        LtxSchemaType::Schema(part) => GameFieldShape::Records {
          part: GameLtxSchemaPart::find_path(parts, part),
        },
        items => GameFieldShape::List {
          value: describe_value(items),
        },
      },
      LtxSchemaType::Map { values, .. } => match &**values {
        LtxSchemaType::Schema(part) => GameFieldShape::Map {
          part: GameLtxSchemaPart::find_path(parts, part),
        },
        values => GameFieldShape::NamedValues {
          value: describe_value(values),
        },
      },
      value => GameFieldShape::Value {
        value: describe_value(value),
      },
    }
  }

  /// Describes one `value` of `field`, which has the meanings of its words.
  fn describe_value(schemas: &LtxSchemaSet, value: &LtxSchemaType, field: &LtxSchemaField) -> GameValueDescription {
    GameValueDescription {
      schema: Self::create_schema(value),
      unit: match value {
        LtxSchemaType::Scalar { unit, .. } => unit.clone(),
        _ => None,
      },
      reference: match value {
        LtxSchemaType::Reference(name) => schemas.get_kind(name).map(String::from),
        _ => None,
      },
      words: match value {
        LtxSchemaType::Enum(words) => words
          .iter()
          .map(|word| GameWordDescription {
            name: word.clone(),
            about: field.enum_descriptions.get(word).cloned().unwrap_or_default(),
          })
          .collect(),
        _ => Vec::new(),
      },
    }
  }

  /// Creates the JSON Schema of `value`. One of any value, which is right though it says less, stands for what these
  /// kinds do not use.
  fn create_schema(value: &LtxSchemaType) -> Value {
    match value {
      LtxSchemaType::Scalar { scalar, bounds, .. } => Self::create_scalar_schema(*scalar, bounds),
      LtxSchemaType::Reference(_) => json!({ "type": "string" }),
      LtxSchemaType::Enum(words) => json!({ "type": "string", "enum": words }),
      LtxSchemaType::List { items, min_items, .. } => json!({
        "type": "array",
        "items": Self::create_schema(items),
        "minItems": min_items.unwrap_or_default(),
      }),
      LtxSchemaType::Tuple(items) => json!({
        "type": "array",
        "prefixItems": items.iter().map(|item| Self::create_schema(&item.value)).collect::<Vec<_>>(),
        "minItems": items.iter().filter(|item| !item.is_optional).count(),
        "maxItems": items.len(),
      }),
      _ => json!({}),
    }
  }

  fn create_scalar_schema(scalar: LtxSchemaScalar, bounds: &LtxSchemaBounds) -> Value {
    let bounds: DefinitionBounds = DefinitionBounds {
      min: bounds.min,
      max: bounds.max,
    };

    match scalar {
      LtxSchemaScalar::F32 => GameValueSchema::of_number("number", &bounds),
      LtxSchemaScalar::Vector => json!({
        "type": "array",
        "items": GameValueSchema::of_number("number", &bounds),
        "minItems": 3,
        "maxItems": 3,
      }),
      LtxSchemaScalar::Bool => json!({ "type": "boolean" }),
      LtxSchemaScalar::String => json!({ "type": "string" }),
      _ => json!({}),
    }
  }
}
