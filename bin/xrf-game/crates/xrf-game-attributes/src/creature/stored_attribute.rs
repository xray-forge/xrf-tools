use xrf_game_archive::Archived;

use crate::attribute::attribute_id::AttributeId;

/// The base value a creature's row keeps for one stored attribute.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct StoredAttribute {
  #[archived(required)]
  pub attribute: AttributeId,
  pub value: f32,
}
