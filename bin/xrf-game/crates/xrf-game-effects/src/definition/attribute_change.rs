use xrf_game_attributes::AttributeId;

/// Change that an effect makes once, when it is put on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeChange {
  pub attribute: AttributeId,
  /// Amount added to the value of the attribute.
  pub amount: f32,
}
