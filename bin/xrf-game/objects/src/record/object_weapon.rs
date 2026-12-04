use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Weapon row: the magazine and addons a weapon keeps offline as well as online (`CSE_ALifeItemWeapon`). The magazine
/// holds one ammo type at a time, as a save keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectWeapon {
  /// Rounds in the magazine (`a_elapsed`).
  pub rounds: u16,
  /// The loaded rounds' place in the weapon's `ammo_class` list (`ammo_type`).
  pub ammo_type: u8,
  /// Attached addons by `CSE_ALifeItemWeapon::EWeaponAddonState` bits: scope 1, grenade launcher 2, silencer 4.
  pub addon_flags: u8,
}

impl ObjectWeapon {
  /// Scope attached.
  pub const ADDON_SCOPE: u8 = 1;

  /// Grenade launcher attached.
  pub const ADDON_GRENADE_LAUNCHER: u8 = 2;

  /// Silencer attached.
  pub const ADDON_SILENCER: u8 = 4;

  /// Whether every addon bit in `addon` is attached.
  pub fn has_addon(&self, addon: u8) -> bool {
    self.addon_flags & addon == addon
  }
}

impl StateDigest for ObjectWeapon {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      rounds,
      ammo_type,
      addon_flags,
    } = self;

    rounds.digest(hasher);
    ammo_type.digest(hasher);
    addon_flags.digest(hasher);
  }
}
