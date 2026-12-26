use serde::Serialize;
use xrf_game_attributes::AttributeId;
use xrf_game_definition::Definition;

/// A change an effect makes once, as it is put on.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct AttributeChange {
  /// The attribute it changes.
  pub attribute: AttributeId,
  /// What is added to its value.
  pub amount: f32,
}
