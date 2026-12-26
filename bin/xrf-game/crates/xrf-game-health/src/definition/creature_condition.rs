use std::time::Duration;

use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::creature_hunger::CreatureHunger;
use crate::definition::creature_limp::CreatureLimp;

/// What hits, wounds and time do to a creature's health. xray16: `CEntityCondition` and its `SConditionChangeV`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct CreatureCondition {
  /// The share of a hit's power taken from health.
  #[field(default = 1.0, min = 0)]
  pub health_share: f32,
  /// The share of a hit's power taken from stamina, whatever bone it struck.
  #[field(default = 0.5, min = 0)]
  pub stamina_share: f32,
  /// The health above which a hit that would kill the creature spares it instead.
  #[field(default = 0.0, min = 0)]
  pub killing_hit_threshold: f32,
  /// The health a spared creature is left at.
  #[field(default = 0.0, min = 0)]
  pub last_chance_health: f32,
  /// How long a spared creature takes no harm.
  #[field(default = 0.0, min = 0, unit = "seconds")]
  pub invulnerable_time: f32,
  /// The health lost for each unit its wounds bleed by.
  #[field(default = 0.0, unit = "health a game second")]
  pub bleeding_rate: f32,
  /// What the size of all its wounds is multiplied by to bleed.
  #[field(default = 1.0)]
  pub bleeding_factor: f32,
  /// The size each kind of a wound closes by.
  #[field(default = 0.0, unit = "size a game second")]
  pub wound_healing_rate: f32,
  /// The size below which a kind of a wound closes whole.
  #[field(default = 0.0, min = 0)]
  pub min_wound_size: f32,
  /// The health regained.
  #[field(default = 0.0, unit = "health a game second")]
  pub health_restore_rate: f32,
  /// The radiation that leaves it.
  #[field(default = 0.0, unit = "radiation a game second")]
  pub radiation_rate: f32,
  /// The health lost for each unit of radiation it holds.
  #[field(default = 0.0, unit = "health a game second")]
  pub radiation_health_rate: f32,
  /// How hunger feeds or starves it; without it, hunger does neither.
  pub hunger: Option<CreatureHunger>,
  /// The health it limps at; without it, it never limps of its wounds.
  pub limp: Option<CreatureLimp>,
}

impl Default for CreatureCondition {
  /// Losing a hit's whole power, and half of it from stamina, with no last chance.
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
  /// Returns how long a spared creature takes no harm, the longest there is for a time past counting.
  pub fn get_invulnerable_time(&self) -> Duration {
    Duration::try_from_secs_f32(self.invulnerable_time).unwrap_or(Duration::MAX)
  }
}
