use xrf_game_objects::{StateDigest, StateHasher};

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::attribute_modifier::AttributeModifier;
use crate::modifier::modifier_operation::ModifierOperation;

/// Every active modifier on one attribute of a creature summed, Unreal's `FAggregator`: the additions to its base and
/// the product of its factors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeAggregate {
  pub attribute: AttributeId,
  pub add: f32,
  pub multiply: f32,
}

impl StateDigest for AttributeAggregate {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      attribute,
      add,
      multiply,
    } = self;

    attribute.digest(hasher);
    add.digest(hasher);
    multiply.digest(hasher);
  }
}

impl AttributeAggregate {
  /// No change to `attribute`.
  pub fn new(attribute: AttributeId) -> Self {
    Self {
      attribute,
      add: 0.0,
      multiply: 1.0,
    }
  }

  /// Folds `modifier`, `times` over, into the sums.
  pub fn add_modifier(&mut self, modifier: &AttributeModifier, times: u16) {
    match modifier.operation {
      ModifierOperation::Add => self.add += modifier.magnitude * f32::from(times),
      ModifierOperation::Multiply => self.multiply *= modifier.magnitude.powi(i32::from(times)),
    }
  }

  /// Returns `base` with the sums applied, before any range.
  pub fn apply(&self, base: f32) -> f32 {
    (base + self.add) * self.multiply
  }
}
