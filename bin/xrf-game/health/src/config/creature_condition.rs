use std::time::Duration;

use xrf_game_config::ConfigReader;

/// What turns a creature's hits into lost health, `CEntityCondition::LoadCondition` from its `condition_sect`: the share
/// of a hit's power it loses, and the last chance, which spares a creature above a health from a hit that would kill it,
/// leaving it at a set health and unharmed for a while.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureCondition {
  /// Share of a hit's power taken from health (`health_hit_part`).
  pub health_hit_part: f32,
  /// Health above which a killing hit spares the creature (`killing_hit_treshold`, 0 for none).
  pub killing_hit_threshold: f32,
  /// Health a spared creature is left at (`last_chance_health`).
  pub last_chance_health: f32,
  /// How long a spared creature takes no harm (`invulnerable_time`, in milliseconds).
  pub invulnerable_time: Duration,
}

impl Default for CreatureCondition {
  /// Losing a hit's whole power, with no last chance.
  fn default() -> Self {
    Self {
      health_hit_part: 1.0,
      killing_hit_threshold: 0.0,
      last_chance_health: 0.0,
      invulnerable_time: Duration::ZERO,
    }
  }
}

impl CreatureCondition {
  /// Reads a condition section as `LoadCondition` does, `health_hit_part` required.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let fallback: Self = Self::default();
    let milliseconds: f32 = section.read_or("invulnerable_time", 0.0_f32);

    Self {
      health_hit_part: section.require_or("health_hit_part", fallback.health_hit_part),
      killing_hit_threshold: section.read_or("killing_hit_treshold", fallback.killing_hit_threshold),
      last_chance_health: section.read_or("last_chance_health", fallback.last_chance_health),
      invulnerable_time: Duration::from_secs_f32(milliseconds.max(0.0) / 1000.0),
    }
  }
}
