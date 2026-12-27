use serde::Serialize;
use xrf_game_definition::{DefinitionChoice, DefinitionValue};
use xrf_game_expression::ExpressionType;
use xrf_game_objects::ObjectId;

use crate::value::fact_value::FactValue;

/// Type of a fact's value.
#[derive(Clone, Copy, Debug, Default, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FactType {
  /// `true` or `false`, as an info portion the actor has or lacks.
  #[default]
  Boolean,
  /// Whole number, which may be below 0.
  Integer,
  /// Name of a definition of the fact's kind, or `none`.
  Definition,
  /// Object of the game by its id, or `none`.
  Entity,
}

impl FactType {
  /// Text of a definition or an entity that is none.
  pub(crate) const NONE: &'static str = "none";

  /// Returns the type a condition compares the fact by.
  pub(crate) fn to_expression_type(self) -> ExpressionType {
    match self {
      Self::Boolean => ExpressionType::Boolean,
      Self::Integer => ExpressionType::Integer,
      Self::Definition => ExpressionType::Definition,
      Self::Entity => ExpressionType::Entity,
    }
  }

  /// Returns the value of a fact that declares no default.
  pub(crate) fn get_empty(self) -> FactValue {
    match self {
      Self::Boolean => FactValue::Boolean(false),
      Self::Integer => FactValue::Integer(0),
      Self::Definition => FactValue::Definition(None),
      Self::Entity => FactValue::Entity(None),
    }
  }

  /// Reads `text` as a value of this type, as `FactValue` formats it. Whether a named definition exists is not checked.
  ///
  /// # Errors
  ///
  /// Returns the reason it is none, phrased with the field as its subject.
  pub(crate) fn parse_value(self, text: &str) -> Result<FactValue, String> {
    match self {
      Self::Boolean => bool::parse(text).map(FactValue::Boolean),
      Self::Integer => text
        .parse()
        .map(FactValue::Integer)
        .map_err(|_| format!("'{text}' is no whole number from {} to {}", i32::MIN, i32::MAX)),
      Self::Definition => Ok(FactValue::Definition((text != Self::NONE).then(|| String::from(text)))),
      Self::Entity if text == Self::NONE => Ok(FactValue::Entity(None)),
      Self::Entity => text
        .parse()
        .ok()
        .and_then(ObjectId::of_raw)
        .map(|entity| FactValue::Entity(Some(entity)))
        .ok_or_else(|| format!("'{text}' is neither an object's id nor '{}'", Self::NONE)),
    }
  }
}
