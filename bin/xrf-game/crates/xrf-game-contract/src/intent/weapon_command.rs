use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// What a controller asks of the firearm in hand, as `CWeapon::Action` takes its key commands; recorded, so a replay
/// asks alike. A firearm busy with a motion ignores what it cannot take then, as X-Ray does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Archived)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum WeaponCommand {
  /// The trigger pressed or let go (`kWPN_FIRE`).
  #[archived(tag = 0)]
  Fire { is_down: bool },
  /// The sights raised while held (`kWPN_ZOOM`).
  #[archived(tag = 1)]
  Aim { is_down: bool },
  /// Load the magazine (`kWPN_RELOAD`).
  #[archived(tag = 2)]
  Reload,
  /// Turn the fire mode forward or back (`kWPN_FIREMODE_NEXT`, `kWPN_FIREMODE_PREV`).
  #[archived(tag = 3)]
  FireMode { is_next: bool },
  /// Reload with the next ammo type carried (`kWPN_NEXT`).
  #[archived(tag = 4)]
  NextAmmoType,
}
