use serde::Serialize;
use xrf_game_attributes::AttributeId;
use xrf_game_definition::Definition;

/// Change that an effect makes once, when it is put on.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct AttributeChange {
  /// Attribute to change.
  pub attribute: AttributeId,
  /// Amount added to the value of the attribute.
  pub amount: f32,
}
