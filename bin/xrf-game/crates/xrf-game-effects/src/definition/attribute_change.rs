use xrf_game_attributes::AttributeId;
use xrf_game_definition::Definition;

/// An instant change an effect makes once, a stored attribute's in the creature's row, an owned one's by the system
/// that keeps it.
#[derive(Clone, Copy, Debug, Definition, PartialEq)]
pub struct AttributeChange {
  /// The attribute it changes.
  pub attribute: AttributeId,
  /// What is added to its value.
  pub amount: f32,
}
