use xrf_game_objects::{StateDigest, StateHasher};

use crate::attribute::attribute_id::AttributeId;

/// The base value a creature's row keeps for one stored attribute.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoredAttribute {
  pub attribute: AttributeId,
  pub value: f32,
}

impl StateDigest for StoredAttribute {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { attribute, value } = self;

    attribute.digest(hasher);
    value.digest(hasher);
  }
}
