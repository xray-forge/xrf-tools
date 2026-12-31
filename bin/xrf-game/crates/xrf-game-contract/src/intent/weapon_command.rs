use serde::{Deserialize, Serialize};
use xrf_game_serialization::StateSerialize;

/// Command to the weapon in hand, as `CWeapon::Action` takes from keys. It is recorded for replays.
///
/// A weapon busy with a motion ignores a command it cannot take then, as in X-Ray.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, StateSerialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum WeaponCommand {
  /// Press or release of the trigger (`kWPN_FIRE`).
  #[state(tag = 0)]
  Fire { is_down: bool },
  /// Raising of the sights while held (`kWPN_ZOOM`).
  #[state(tag = 1)]
  Aim { is_down: bool },
  /// Reload of the magazine (`kWPN_RELOAD`).
  #[state(tag = 2)]
  Reload,
  /// Switch to the next or previous fire mode (`kWPN_FIREMODE_NEXT`, `kWPN_FIREMODE_PREV`).
  #[state(tag = 3)]
  FireMode { is_next: bool },
  /// Reload with the next ammo type carried (`kWPN_NEXT`).
  #[state(tag = 4)]
  NextAmmoType,
  /// Zoom by a step in or out of the sight aimed through (`kWPN_ZOOM_INC`, `kWPN_ZOOM_DEC`).
  #[state(tag = 5)]
  Zoom { is_in: bool },
  /// Switch to the weapon's second attack, or back to its own (`kWPN_FUNC`).
  #[state(tag = 6)]
  SwitchAttack,
  /// Release of everything held, as when the player's input is taken away. It lets no throw go, which a release of
  /// [`Self::Aim`] does.
  #[state(tag = 7)]
  ReleaseAll,
}
