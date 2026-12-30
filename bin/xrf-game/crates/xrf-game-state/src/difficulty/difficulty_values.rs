use xrf_game_death::LootCountsKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_health::{DamageTypeValues, HealthOverrides};
use xrf_game_objects::ObjectId;

/// Values that difficulties set, each for the system that reads it. The game's are those of every preset chosen, with
/// the ones set by hand over them.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct DifficultyValues {
  /// Multiplier of the hit power of the player's shots.
  #[field(default = 1.0, min = 0)]
  pub damage_dealt: f32,
  /// Multiplier of the power of every hit the player takes, after armour and immunity.
  #[field(default = 1.0, min = 0)]
  pub damage_taken: f32,
  /// Factors on the hits the player takes, by damage type: 1 takes them whole, 0 not at all. A type left out keeps the
  /// player's own.
  #[field(min = 0)]
  pub immunities: DamageTypeValues,
  /// Health above which a hit that would kill the player spares them instead. The player's own without it, as for the
  /// two below.
  #[field(min = 0)]
  pub killing_hit_threshold: Option<f32>,
  /// Health a spared player is left with. Keep it at or below the threshold, or the next killing hit spares them again.
  #[field(min = 0)]
  pub last_chance_health: Option<f32>,
  /// Time a spared player takes no harm.
  #[field(min = 0, unit = "seconds")]
  pub invulnerable_time: Option<f32>,
  /// Counts of what dead stalkers drop. Those named `default` count what they leave out, and everything without them.
  pub death_loot: Option<DefinitionReference<LootCountsKind>>,
}

impl Default for DifficultyValues {
  /// Returns the values of a game that has no difficulty, which are the defaults of the fields.
  fn default() -> Self {
    Self {
      damage_dealt: 1.0,
      damage_taken: 1.0,
      immunities: DamageTypeValues::default(),
      killing_hit_threshold: None,
      last_chance_health: None,
      invulnerable_time: None,
      death_loot: None,
    }
  }
}

impl DifficultyValues {
  /// Returns the values that `player` takes its hits by in place of its own.
  pub(crate) fn get_health_overrides(&self, player: ObjectId) -> HealthOverrides<'_> {
    HealthOverrides {
      creature: player,
      damage_taken: self.damage_taken,
      immunities: &self.immunities,
      killing_hit_threshold: self.killing_hit_threshold,
      last_chance_health: self.last_chance_health,
      invulnerable_time: self.invulnerable_time,
    }
  }
}
