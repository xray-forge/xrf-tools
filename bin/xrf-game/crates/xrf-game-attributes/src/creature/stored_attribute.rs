use xrf_game_archive::Archived;

use crate::attribute::attribute_id::AttributeId;

/// Base value of one stored attribute in a creature's row.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct StoredAttribute {
  #[archived(required)]
  pub attribute: AttributeId,
  pub value: f32,
}
