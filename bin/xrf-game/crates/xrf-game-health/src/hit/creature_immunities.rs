use crate::definition::damage_type_values::DamageTypeValues;
use crate::definition::hit_immunities::HitImmunities;

/// Immunities that a creature takes its hits by now, before its modifiers change them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureImmunities<'a> {
  /// Those of a stalker's visual, else those of the creature.
  pub own: &'a HitImmunities,
  /// Those that the game sets in place of its own, for the damage types they name.
  pub overrides: &'a DamageTypeValues,
}

impl CreatureImmunities<'_> {
  /// Returns the factor on the hits of `damage_type`.
  pub fn get(&self, damage_type: &str) -> f32 {
    self
      .overrides
      .get(damage_type)
      .copied()
      .unwrap_or_else(|| self.own.get(damage_type))
  }
}
