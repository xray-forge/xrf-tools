use crate::damage::damage_rule::DamageRule;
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
  /// Returns the factor on the hits of the damage type of `rule`: that of the type itself, else that of the type it
  /// derives from, each from the overrides first. A type that has neither is taken whole.
  pub fn get(&self, rule: &DamageRule) -> f32 {
    rule
      .find_by(|name| self.overrides.get(name).or_else(|| self.own.factors.get(name)).copied())
      .unwrap_or(1.0)
  }
}
