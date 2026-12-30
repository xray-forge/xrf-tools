use serde::Serialize;
use xrf_game_attributes::{AttributeName, ModifierOperation};
use xrf_game_definition::Definition;

/// Change to an attribute that holds for as long as its effect lasts.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct AttributeModifierDefinition {
  /// Attribute to change: a built-in one, or `immunity_` or `protection_` followed by the name of a damage type.
  pub attribute: AttributeName,
  /// Way the magnitude applies.
  #[field(default = "add")]
  pub operation: ModifierOperation,
  /// Number to add, or the factor.
  pub magnitude: f32,
}
