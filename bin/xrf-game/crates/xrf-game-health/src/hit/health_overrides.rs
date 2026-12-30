use xrf_game_objects::ObjectId;

use crate::definition::creature_condition::CreatureCondition;
use crate::definition::damage_type_values::DamageTypeValues;

/// Values that one creature takes its hits by in place of its definitions', as the game sets them for its player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HealthOverrides<'a> {
  pub creature: ObjectId,
  /// Multiplier of the power of its hits, after armour and immunity.
  pub damage_taken: f32,
  /// Factors on its hits by damage type. A type left out keeps the creature's.
  pub immunities: &'a DamageTypeValues,
  /// Health above which a killing hit spares it. `None` keeps its own, as for the two below.
  pub killing_hit_threshold: Option<f32>,
  /// Health it is left with when spared.
  pub last_chance_health: Option<f32>,
  /// Seconds it takes no harm once spared.
  pub invulnerable_time: Option<f32>,
}

impl HealthOverrides<'_> {
  const NO_IMMUNITIES: &'static DamageTypeValues = &DamageTypeValues::new();

  /// Creates overrides of `creature` that change nothing.
  pub fn new(creature: ObjectId) -> Self {
    Self {
      creature,
      damage_taken: 1.0,
      immunities: Self::NO_IMMUNITIES,
      killing_hit_threshold: None,
      last_chance_health: None,
      invulnerable_time: None,
    }
  }

  /// Returns `overrides` when they are of `creature`, and else some that change nothing.
  pub(crate) fn find(overrides: Option<Self>, creature: ObjectId) -> Self {
    overrides
      .filter(|overrides| overrides.creature == creature)
      .unwrap_or_else(|| Self::new(creature))
  }

  /// Returns `condition` with the last chance given here.
  pub(crate) fn apply(&self, condition: &CreatureCondition) -> CreatureCondition {
    CreatureCondition {
      killing_hit_threshold: self.killing_hit_threshold.unwrap_or(condition.killing_hit_threshold),
      last_chance_health: self.last_chance_health.unwrap_or(condition.last_chance_health),
      invulnerable_time: self.invulnerable_time.unwrap_or(condition.invulnerable_time),
      ..condition.clone()
    }
  }
}
