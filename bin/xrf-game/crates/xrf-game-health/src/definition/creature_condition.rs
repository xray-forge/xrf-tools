use std::time::Duration;

use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::creature_hunger::CreatureHunger;
use crate::definition::creature_limp::CreatureLimp;

/// Effect of hits, wounds and time on a creature's health. xray16: `CEntityCondition` and its `SConditionChangeV`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct CreatureCondition {
  /// Share of a hit's power taken from health.
  #[field(default = 1.0, min = 0)]
  pub health_share: f32,
  /// Share of a hit's power taken from stamina, on any bone.
  #[field(default = 0.5, min = 0)]
  pub stamina_share: f32,
  /// Health above which a killing hit spares the creature instead.
  #[field(default = 0.0, min = 0)]
  pub killing_hit_threshold: f32,
  /// Health a spared creature is left with.
  #[field(default = 0.0, min = 0)]
  pub last_chance_health: f32,
  /// Time a spared creature takes no harm.
  #[field(default = 0.0, min = 0, unit = "seconds")]
  pub invulnerable_time: f32,
  /// Health lost for each unit of bleeding.
  #[field(default = 0.0, unit = "health a game second")]
  pub bleeding_rate: f32,
  /// Factor that turns the size of all wounds into bleeding.
  #[field(default = 1.0)]
  pub bleeding_factor: f32,
  /// Size by which each damage type of a wound closes.
  #[field(default = 0.0, unit = "size a game second")]
  pub wound_healing_rate: f32,
  /// Size below which a damage type of a wound closes at once.
  #[field(default = 0.0, min = 0)]
  pub min_wound_size: f32,
  /// Health regained.
  #[field(default = 0.0, unit = "health a game second")]
  pub health_restore_rate: f32,
  /// Radiation lost.
  #[field(default = 0.0, unit = "radiation a game second")]
  pub radiation_rate: f32,
  /// Health lost for each unit of radiation the creature holds.
  #[field(default = 0.0, unit = "health a game second")]
  pub radiation_health_rate: f32,
  /// Effect of hunger on health. Without it, hunger has none.
  pub hunger: Option<CreatureHunger>,
  /// Health at which the creature limps. Without it, low health never makes it limp.
  pub limp: Option<CreatureLimp>,
}

impl Default for CreatureCondition {
  /// Creates a condition where a hit takes its whole power from health and half of it from stamina, without a last
  /// chance.
  fn default() -> Self {
    Self {
      health_share: 1.0,
      stamina_share: 0.5,
      killing_hit_threshold: 0.0,
      last_chance_health: 0.0,
      invulnerable_time: 0.0,
      bleeding_rate: 0.0,
      bleeding_factor: 1.0,
      wound_healing_rate: 0.0,
      min_wound_size: 0.0,
      health_restore_rate: 0.0,
      radiation_rate: 0.0,
      radiation_health_rate: 0.0,
      hunger: None,
      limp: None,
    }
  }
}

impl CreatureCondition {
  /// Returns the time a spared creature takes no harm. A value too large for a duration gives the longest one.
  pub fn get_invulnerable_time(&self) -> Duration {
    Duration::try_from_secs_f32(self.invulnerable_time).unwrap_or(Duration::MAX)
  }
}
