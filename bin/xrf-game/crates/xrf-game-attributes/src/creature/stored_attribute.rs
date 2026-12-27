use xrf_game_serialization::StateSerialize;

use crate::attribute::attribute_id::AttributeId;

/// Base value of one stored attribute in a creature's row.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct StoredAttribute {
  #[state(required)]
  pub attribute: AttributeId,
  pub value: f32,
}
