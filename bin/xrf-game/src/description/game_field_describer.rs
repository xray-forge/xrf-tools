use xrf_game_definition::{
  DefinitionBounds, DefinitionFieldSchema, DefinitionPresence, DefinitionShape, DefinitionValueType,
};
use xrf_game_wire::{GameFieldDescription, GameFieldShape, GameValueDescription, GameWordDescription};

use crate::description::game_definition_part::GameDefinitionPart;
use crate::description::game_value_schema::GameValueSchema;

/// Describes the fields that a `Definition` declares: those of definitions and the parameters of script functions.
pub(crate) struct GameFieldDescriber;

impl GameFieldDescriber {
  /// Describes `field`, naming the part it holds as `parts` do. A field of values needs none.
  pub(crate) fn describe(field: &DefinitionFieldSchema, parts: &[GameDefinitionPart]) -> GameFieldDescription {
    GameFieldDescription {
      name: String::from(field.name),
      about: String::from(field.help),
      shape: match field.shape {
        DefinitionShape::Value(value) => GameFieldShape::Value {
          value: Self::describe_value(value, &field.bounds, field.unit),
        },
        DefinitionShape::List(value) => GameFieldShape::List {
          value: Self::describe_value(value, &field.bounds, field.unit),
        },
        DefinitionShape::NamedValues(value) => GameFieldShape::NamedValues {
          value: Self::describe_value(value, &field.bounds, field.unit),
        },
        DefinitionShape::ReferenceValues { kind, value } => GameFieldShape::ReferenceValues {
          kind: String::from(kind),
          value: Self::describe_value(value, &field.bounds, field.unit),
        },
        DefinitionShape::Part(part) => GameFieldShape::Part {
          part: GameDefinitionPart::find_name(parts, part()),
          is_optional: field.presence == DefinitionPresence::Optional,
        },
        DefinitionShape::Records(record) => GameFieldShape::Records {
          part: GameDefinitionPart::find_name(parts, record()),
        },
        DefinitionShape::Map(part) | DefinitionShape::OrderedMap(part) => GameFieldShape::Map {
          part: GameDefinitionPart::find_name(parts, part()),
        },
      },
      default: match field.presence {
        DefinitionPresence::Default(text) => Some(String::from(text)),
        DefinitionPresence::Required | DefinitionPresence::Optional => None,
      },
      is_required: field.is_required(),
    }
  }

  /// Describes one `value`, its numbers within `bounds` and in `unit`.
  pub(crate) fn describe_value(
    value: DefinitionValueType,
    bounds: &DefinitionBounds,
    unit: Option<&str>,
  ) -> GameValueDescription {
    GameValueDescription {
      schema: GameValueSchema::of_value(value, bounds),
      unit: unit.map(String::from),
      reference: match value {
        DefinitionValueType::Reference(kind) => Some(String::from(kind)),
        _ => None,
      },
      words: value
        .get_choices()
        .iter()
        .map(|choice| GameWordDescription {
          name: String::from(choice.name),
          about: String::from(choice.help),
        })
        .collect(),
    }
  }
}
