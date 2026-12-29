use xrf_game_serialization::StateSerialize;
use xrf_weapon::WeaponAddonKind;

/// Weapon row (`CSE_ALifeItemWeapon`): the magazine, which holds one ammo type at a time, and the addons, kept offline
/// too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct ObjectWeapon {
  /// Rounds in the magazine (`a_elapsed`).
  pub rounds: u16,
  /// Index of the loaded ammo in the weapon's `ammo_class` list (`ammo_type`).
  pub ammo_type: u8,
  /// Attached addons, one [`WeaponAddonKind::get_flag`] bit each.
  pub addon_flags: u8,
}

impl ObjectWeapon {
  /// A new weapon: an empty magazine for the first ammo type, and no addons.
  pub const NEW: Self = Self {
    rounds: 0,
    ammo_type: 0,
    addon_flags: 0,
  };

  /// Returns whether an addon of `kind` is attached.
  pub fn has_addon(&self, kind: WeaponAddonKind) -> bool {
    self.addon_flags & kind.get_flag() != 0
  }
}
