use serde::Serialize;
use xrf_game_archive::Archived;
use xrf_game_definition::Definition;

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::modifier_operation::ModifierOperation;

/// Change to an attribute that holds for as long as its effect lasts.
#[derive(Clone, Copy, Debug, PartialEq, Archived, Definition, Serialize)]
pub struct AttributeModifier {
  /// Attribute to change.
  #[archived(required)]
  pub attribute: AttributeId,
  /// Way the magnitude applies.
  #[archived(required)]
  #[field(default = "add")]
  pub operation: ModifierOperation,
  /// Number to add, or the factor.
  pub magnitude: f32,
}
