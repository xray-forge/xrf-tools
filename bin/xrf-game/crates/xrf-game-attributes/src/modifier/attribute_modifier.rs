use xrf_game_objects::{StateDigest, StateHasher};

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::modifier_operation::ModifierOperation;

/// One change an active effect makes to an attribute's current value while it lasts, Unreal's `FGameplayModifierInfo`;
/// the base is never written, so the change ends with its effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeModifier {
  pub attribute: AttributeId,
  pub operation: ModifierOperation,
  pub magnitude: f32,
}

impl StateDigest for AttributeModifier {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      attribute,
      operation,
      magnitude,
    } = self;

    attribute.digest(hasher);
    operation.digest(hasher);
    magnitude.digest(hasher);
  }
}
