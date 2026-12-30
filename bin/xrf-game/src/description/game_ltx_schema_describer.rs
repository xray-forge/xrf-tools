use serde_json::{Value, json};
use xrf_game_definition::DefinitionBounds;
use xrf_game_wire::{
  GameDefinitionKindDescription, GameDefinitionPartDescription, GameFieldDescription, GameFieldShape,
  GamePartContainer, GameValueDescription,
};
use xrf_ltx_schema::{
  LtxSchema, LtxSchemaBounds, LtxSchemaField, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaSet, LtxSchemaType,
};

use crate::description::game_value_schema::GameValueSchema;

/// Describes kinds of definition from LTX schemas, those whose fields are single values and lists of them.
pub(crate) struct GameLtxSchemaDescriber;

impl GameLtxSchemaDescriber {
  /// Describes each kind that `schemas` govern.
  pub(crate) fn describe(schemas: &LtxSchemaSet) -> Vec<GameDefinitionKindDescription> {
    schemas
      .list_kinds()
      .map(|(kind, schema)| Self::describe_kind(schemas, kind, schema))
      .collect()
  }

  fn describe_kind(schemas: &LtxSchemaSet, kind: &str, schema: &LtxSchema) -> GameDefinitionKindDescription {
    GameDefinitionKindDescription {
      name: String::from(kind),
      parts: vec![GameDefinitionPartDescription {
        paths: vec![String::new()],
        container: GamePartContainer::Single,
        about: schema.description.clone(),
        fields: schema
          .fields
          .iter()
          .map(|(name, field)| Self::describe_field(schemas, name, field))
          .collect(),
        variants: None,
      }],
    }
  }

  fn describe_field(schemas: &LtxSchemaSet, name: &str, field: &LtxSchemaField) -> GameFieldDescription {
    GameFieldDescription {
      name: String::from(name),
      about: field.description.clone(),
      shape: match &field.value {
        LtxSchemaType::List { items, .. } => GameFieldShape::List {
          value: Self::describe_value(schemas, items),
        },
        value => GameFieldShape::Value {
          value: Self::describe_value(schemas, value),
        },
      },
      default: match &field.presence {
        LtxSchemaPresence::Default(value) => Some(value.to_string()),
        LtxSchemaPresence::Required | LtxSchemaPresence::Optional => None,
      },
      is_required: field.presence == LtxSchemaPresence::Required,
    }
  }

  fn describe_value(schemas: &LtxSchemaSet, value: &LtxSchemaType) -> GameValueDescription {
    let (schema, unit, reference) = match value {
      LtxSchemaType::Scalar { scalar, bounds, unit } => (Self::create_schema(*scalar, bounds), unit.clone(), None),
      LtxSchemaType::Reference(name) => (
        json!({ "type": "string" }),
        None,
        schemas.get_kind(name).map(String::from),
      ),
      // Told as any value, which is right though it says less.
      _ => (json!({}), None, None),
    };

    GameValueDescription {
      schema,
      unit,
      reference,
      words: Vec::new(),
    }
  }

  /// Creates the JSON Schema of a `scalar` within `bounds`, one of any value for what these kinds do not use.
  fn create_schema(scalar: LtxSchemaScalar, bounds: &LtxSchemaBounds) -> Value {
    match scalar {
      LtxSchemaScalar::F32 => GameValueSchema::of_number(
        "number",
        &DefinitionBounds {
          min: bounds.min,
          max: bounds.max,
        },
      ),
      LtxSchemaScalar::Bool => json!({ "type": "boolean" }),
      LtxSchemaScalar::String => json!({ "type": "string" }),
      _ => json!({}),
    }
  }
}
