use xrf_game_attributes::AttributeId;

/// An instant change an effect makes once: `amount` added to the attribute's value, a stored attribute's in the
/// creature's row, an owned one's by the system that keeps it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeChange {
  pub attribute: AttributeId,
  pub amount: f32,
}
