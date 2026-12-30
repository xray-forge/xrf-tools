use crate::attribute::attribute_id::AttributeId;
use crate::modifier::modifier_operation::ModifierOperation;

/// Change to an attribute that holds for as long as its effect lasts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeModifier {
  pub attribute: AttributeId,
  /// Way the magnitude applies.
  pub operation: ModifierOperation,
  /// Number to add, or the factor.
  pub magnitude: f32,
}
