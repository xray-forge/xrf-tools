use serde::Serialize;
use xrf_game_definition::Definition;

use crate::attribute::attribute_name::AttributeName;
use crate::modifier::modifier_operation::ModifierOperation;

/// Change to an attribute that a definition file writes. It holds for as long as what gives it: an effect while it
/// lasts, an item while it is worn.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct AttributeModifierDefinition {
  /// Attribute to change: a built-in one, `immunity_` or `protection_` followed by the name of a damage type, or one
  /// of the weapon in hand, whose names start with `weapon_`.
  pub attribute: AttributeName,
  /// Way the magnitude applies.
  #[field(default = "add")]
  pub operation: ModifierOperation,
  /// Number to add, or the factor.
  pub magnitude: f32,
}
