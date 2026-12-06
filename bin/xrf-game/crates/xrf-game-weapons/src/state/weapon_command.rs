use serde::{Deserialize, Serialize};
use xrf_game_objects::{StateDigest, StateHasher};

/// What the player asks of the firearm in hand, as `CWeapon::Action` takes its key commands; recorded, so a replay asks
/// alike. A firearm busy with a motion ignores what it cannot take then, as X-Ray does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponCommand {
  /// The trigger pressed or let go (`kWPN_FIRE`).
  Fire { is_down: bool },
  /// The sights raised while held (`kWPN_ZOOM`).
  Aim { is_down: bool },
  /// Load the magazine (`kWPN_RELOAD`).
  Reload,
  /// Turn the fire mode forward or back (`kWPN_FIREMODE_NEXT`, `kWPN_FIREMODE_PREV`).
  FireMode { is_next: bool },
  /// Reload with the next ammo type carried (`kWPN_NEXT`).
  NextAmmoType,
}

impl StateDigest for WeaponCommand {
  fn digest(&self, hasher: &mut StateHasher) {
    let (kind, flag): (u8, bool) = match *self {
      Self::Fire { is_down } => (0, is_down),
      Self::Aim { is_down } => (1, is_down),
      Self::Reload => (2, false),
      Self::FireMode { is_next } => (3, is_next),
      Self::NextAmmoType => (4, false),
    };

    kind.digest(hasher);
    flag.digest(hasher);
  }
}
