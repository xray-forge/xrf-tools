use xrf_game_attributes::ModifierOperation;

use crate::shot::attack_modifier::AttackModifier;
use crate::shot::attack_source::AttackSource;

/// Value of a shot or a strike, with what made it so.
#[derive(Clone, Debug, PartialEq)]
pub struct AttackValue {
  /// Value of the definition.
  pub base: f32,
  /// Value now.
  pub current: f32,
  /// What changed it after the modifiers of its attribute, in order. A source that changes nothing is not listed.
  pub modifiers: Vec<AttackModifier>,
}

impl AttackValue {
  /// Creates a value of `base` that no attribute has.
  pub(crate) const fn new(base: f32) -> Self {
    Self::of_attribute(base, base)
  }

  /// Creates the value of an attribute, whose modifiers leave `current` of its `base`.
  pub(crate) const fn of_attribute(base: f32, current: f32) -> Self {
    Self {
      base,
      current,
      modifiers: Vec::new(),
    }
  }

  /// Returns the value multiplied by the `factor` of `source`.
  #[must_use]
  pub(crate) fn multiply(self, source: AttackSource, factor: f32) -> Self {
    let current: f32 = self.current * factor;

    self.change(source, ModifierOperation::Multiply, factor, current)
  }

  /// Returns the value with the `amount` of `source` added.
  #[must_use]
  pub(crate) fn add(self, source: AttackSource, amount: f32) -> Self {
    let current: f32 = self.current + amount;

    self.change(source, ModifierOperation::Add, amount, current)
  }

  /// Returns the value as `source` leaves it at `current`.
  fn change(mut self, source: AttackSource, operation: ModifierOperation, magnitude: f32, current: f32) -> Self {
    if current != self.current {
      self.current = current;
      self.modifiers.push(AttackModifier {
        source,
        operation,
        magnitude,
      });
    }

    self
  }
}
