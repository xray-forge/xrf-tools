use serde::Serialize;
use xrf_game_attributes::AttributeName;
use xrf_game_definition::Definition;

/// Change that an effect makes once, when it is put on.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct AttributeChangeDefinition {
  /// Attribute to change: a built-in one, or `immunity_` or `protection_` followed by the name of a damage type.
  pub attribute: AttributeName,
  /// Amount added to the value of the attribute.
  pub amount: f32,
}
