use crate::attribute::attribute_id::AttributeId;
use crate::modifier::modifier_operation::ModifierOperation;

/// Change to an attribute that holds for as long as what gives it: an effect while it lasts, an item while it is worn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeModifier {
  pub attribute: AttributeId,
  /// Way the magnitude applies.
  pub operation: ModifierOperation,
  /// Number to add, or the factor.
  pub magnitude: f32,
}

impl AttributeModifier {
  /// Returns the modifier at `share` of its strength, from 0, which changes nothing, to 1.
  pub fn scale(self, share: f32) -> Self {
    // At full strength a factor keeps its exact value, which the other form may round.
    if share == 1.0 {
      return self;
    }

    Self {
      magnitude: match self.operation {
        ModifierOperation::Add => self.magnitude * share,
        ModifierOperation::Multiply => 1.0 + (self.magnitude - 1.0) * share,
      },
      ..self
    }
  }
}
