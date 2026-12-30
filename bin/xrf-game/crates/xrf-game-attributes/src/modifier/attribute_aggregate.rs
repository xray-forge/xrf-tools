use xrf_game_serialization::StateSerialize;

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::attribute_modifier::AttributeModifier;
use crate::modifier::modifier_operation::ModifierOperation;

/// Sum of all modifiers on one attribute of a creature, like Unreal's `FAggregator`: the additions to its base, and the
/// product of its factors.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct AttributeAggregate {
  #[state(required)]
  pub attribute: AttributeId,
  pub add: f32,
  pub multiply: f32,
}

impl AttributeAggregate {
  /// Creates an aggregate that does not change `attribute`.
  pub fn new(attribute: AttributeId) -> Self {
    Self {
      attribute,
      add: 0.0,
      multiply: 1.0,
    }
  }

  /// Adds `modifier` to the sums, `times` over.
  pub fn add_modifier(&mut self, modifier: &AttributeModifier, times: u16) {
    match modifier.operation {
      ModifierOperation::Add => self.add += modifier.magnitude * f32::from(times),
      ModifierOperation::Multiply => self.multiply *= modifier.magnitude.powi(i32::from(times)),
    }
  }

  /// Adds the sum and the factors of `next` after those already here.
  pub fn join(&mut self, next: &Self) {
    self.add += next.add;
    self.multiply *= next.multiply;
  }

  /// Returns `base` with the sums applied, before the range of the attribute.
  pub fn apply(&self, base: f32) -> f32 {
    (base + self.add) * self.multiply
  }
}
