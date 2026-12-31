use serde::Serialize;
use xrf_game_objects::EntityName;

use crate::time_to_kill::time_to_kill_zone::TimeToKillZone;

/// Row of the time to kill: one gun with one of its rounds, against a target in one set of gear.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeToKillRow {
  pub weapon: EntityName,
  pub ammo: EntityName,
  /// Items that the target wears.
  pub worn: Vec<EntityName>,
  /// Bullets of one shot.
  pub pellets: u32,
  /// Power of each bullet as it leaves the gun.
  pub power: f32,
  pub armor_piercing: f32,
  /// Zones of the target, by name.
  pub zones: Vec<TimeToKillZone>,
}
