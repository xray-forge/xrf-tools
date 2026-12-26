use serde::Serialize;
use xrf_game_archive::Archived;
use xrf_game_definition::Definition;

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::modifier_operation::ModifierOperation;

/// A change an effect makes to an attribute for as long as it lasts, and which ends with it.
#[derive(Clone, Copy, Debug, PartialEq, Archived, Definition, Serialize)]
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
