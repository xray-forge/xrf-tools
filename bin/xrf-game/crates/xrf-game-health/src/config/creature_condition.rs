use std::time::Duration;

use serde::Serialize;
use xrf_game_config::ConfigReader;

use crate::config::creature_hunger::CreatureHunger;
use crate::config::creature_limp::CreatureLimp;

/// What turns a creature's hits into lost health, `CEntityCondition::LoadCondition` from its `condition_sect`: the
/// share of a hit's power it loses, and the last chance, which spares a creature above a health from a hit that would
/// kill it, leaving it at a set health and unharmed for a while; and from its `SConditionChangeV`, how its wounds bleed
/// and close and how its health returns and how radiation leaves it and harms it; and the actor's hunger and limp.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreatureCondition {
  /// Share of a hit's power taken from health (`health_hit_part`).
  pub health_hit_part: f32,
  /// Share of a hit's power taken from stamina (`power_hit_part`), whatever bone it struck.
  pub power_hit_part: f32,
  /// Health above which a killing hit spares the creature (`killing_hit_treshold`, 0 for none).
  pub killing_hit_threshold: f32,
  /// Health a spared creature is left at (`last_chance_health`).
  pub last_chance_health: f32,
  /// How long a spared creature takes no harm (`invulnerable_time`, in milliseconds).
  pub invulnerable_time: Duration,
  /// Health lost a game second for each unit its wounds bleed by (`bleeding_v`).
  pub bleeding_rate: f32,
  /// What its wounds' sizes together are taken by to bleed (`bleed_speed_k`).
  pub bleeding_factor: f32,
  /// Size each kind of a wound closes by a game second (`wound_incarnation_v`).
  pub wound_healing_rate: f32,
  /// Size below which a kind of a wound closes whole (`min_wound_size`).
  pub min_wound_size: f32,
  /// Health regained a game second (`health_restore_v`).
  pub health_restore_rate: f32,
  /// Radiation that leaves it a game second (`radiation_v`).
  pub radiation_rate: f32,
  /// Health lost a game second for each unit of radiation it holds (`radiation_health_v`).
  pub radiation_health_rate: f32,
  /// How hunger feeds or starves its health, the actor's alone.
  pub hunger: Option<CreatureHunger>,
  /// The health it limps at, the actor's alone; `None` for one that never limps of its wounds.
  pub limp: Option<CreatureLimp>,
}

impl Default for CreatureCondition {
  /// Losing a hit's whole power, and half of it from stamina (`m_fPowerHitPart`'s start), with no last chance.
  fn default() -> Self {
    Self {
      health_hit_part: 1.0,
      power_hit_part: 0.5,
      killing_hit_threshold: 0.0,
      last_chance_health: 0.0,
      invulnerable_time: Duration::ZERO,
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
  /// Reads a condition section as `LoadCondition` and `SConditionChangeV::load` do, `health_hit_part`,
  /// `power_hit_part`, `bleeding_v`, `wound_incarnation_v`, `min_wound_size`, `radiation_v` and `radiation_health_v`
  /// required, and where `is_actor` its hunger and limp as `CActorCondition::LoadCondition` reads them.
  pub fn read(section: &mut ConfigReader<'_, '_>, is_actor: bool) -> Self {
    let fallback: Self = Self::default();
    let milliseconds: f32 = section.read_or("invulnerable_time", 0.0_f32);

    Self {
      health_hit_part: section.require_or("health_hit_part", fallback.health_hit_part),
      power_hit_part: section.require_or("power_hit_part", fallback.power_hit_part),
      killing_hit_threshold: section.read_or("killing_hit_treshold", fallback.killing_hit_threshold),
      last_chance_health: section.read_or("last_chance_health", fallback.last_chance_health),
      invulnerable_time: Duration::from_secs_f32(milliseconds.max(0.0) / 1000.0),
      bleeding_rate: section.require_or("bleeding_v", fallback.bleeding_rate),
      bleeding_factor: section.read_or("bleed_speed_k", fallback.bleeding_factor),
      wound_healing_rate: section.require_or("wound_incarnation_v", fallback.wound_healing_rate),
      min_wound_size: section.require_or("min_wound_size", fallback.min_wound_size),
      health_restore_rate: section.read_or("health_restore_v", fallback.health_restore_rate),
      radiation_rate: section.require_or("radiation_v", fallback.radiation_rate),
      radiation_health_rate: section.require_or("radiation_health_v", fallback.radiation_health_rate),
      hunger: is_actor.then(|| CreatureHunger::read(section)),
      limp: if is_actor { CreatureLimp::read(section) } else { None },
    }
  }
}
