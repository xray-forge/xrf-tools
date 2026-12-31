use xrf_game_attributes::ModifierOperation;

use crate::shot::attack_source::AttackSource;

/// Change that one source makes to a value of a shot or a strike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttackModifier {
  pub source: AttackSource,
  /// Way the magnitude applies.
  pub operation: ModifierOperation,
  /// Number to add, or the factor.
  pub magnitude: f32,
}
