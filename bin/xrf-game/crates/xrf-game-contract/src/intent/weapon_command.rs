use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// Command to the firearm in hand, as `CWeapon::Action` takes from keys. It is recorded for replays.
///
/// A firearm busy with a motion ignores a command it cannot take then, as in X-Ray.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Archived)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum WeaponCommand {
  /// Press or release of the trigger (`kWPN_FIRE`).
  #[archived(tag = 0)]
  Fire { is_down: bool },
  /// Raising of the sights while held (`kWPN_ZOOM`).
  #[archived(tag = 1)]
  Aim { is_down: bool },
  /// Reload of the magazine (`kWPN_RELOAD`).
  #[archived(tag = 2)]
  Reload,
  /// Switch to the next or previous fire mode (`kWPN_FIREMODE_NEXT`, `kWPN_FIREMODE_PREV`).
  #[archived(tag = 3)]
  FireMode { is_next: bool },
  /// Reload with the next ammo type carried (`kWPN_NEXT`).
  #[archived(tag = 4)]
  NextAmmoType,
}
