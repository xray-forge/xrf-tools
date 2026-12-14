use xrf_game_archive::Archived;

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::modifier_operation::ModifierOperation;

/// One change an active effect makes to an attribute's current value while it lasts, Unreal's `FGameplayModifierInfo`;
/// the base is never written, so the change ends with its effect.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct AttributeModifier {
  #[archived(required)]
  pub attribute: AttributeId,
  #[archived(required)]
  pub operation: ModifierOperation,
  pub magnitude: f32,
}
