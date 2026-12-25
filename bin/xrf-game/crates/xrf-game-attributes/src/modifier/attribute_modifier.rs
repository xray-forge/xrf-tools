use xrf_game_archive::Archived;
use xrf_game_definition::Definition;

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::modifier_operation::ModifierOperation;

/// One change an active effect makes to an attribute's current value while it lasts, Unreal's `FGameplayModifierInfo`;
/// the base is never written, so the change ends with its effect.
#[derive(Clone, Copy, Debug, PartialEq, Archived, Definition)]
pub struct AttributeModifier {
  /// The attribute it changes.
  #[archived(required)]
  pub attribute: AttributeId,
  /// How its magnitude is taken.
  #[archived(required)]
  #[field(default = "add")]
  pub operation: ModifierOperation,
  /// The number added, or the factor.
  pub magnitude: f32,
}
