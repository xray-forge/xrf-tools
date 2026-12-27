use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_game_serialization::StateSerialize;

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::modifier_operation::ModifierOperation;

/// Change to an attribute that holds for as long as its effect lasts.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize, Definition, Serialize)]
pub struct AttributeModifier {
  /// Attribute to change.
  #[state(required)]
  pub attribute: AttributeId,
  /// Way the magnitude applies.
  #[state(required)]
  #[field(default = "add")]
  pub operation: ModifierOperation,
  /// Number to add, or the factor.
  pub magnitude: f32,
}
