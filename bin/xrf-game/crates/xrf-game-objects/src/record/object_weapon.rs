use xrf_game_archive::Archived;
use xrf_weapon::WeaponAddonKind;

/// Weapon row: the magazine and addons a weapon keeps offline as well as online (`CSE_ALifeItemWeapon`). The magazine
/// holds one ammo type at a time, as a save keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct ObjectWeapon {
  /// Rounds in the magazine (`a_elapsed`).
  pub rounds: u16,
  /// The loaded rounds' place in the weapon's `ammo_class` list (`ammo_type`).
  pub ammo_type: u8,
  /// Attached addons, a bit of [`WeaponAddonKind::get_flag`] each.
  pub addon_flags: u8,
}

impl ObjectWeapon {
  /// Whether an addon of `kind` is attached.
  pub fn has_addon(&self, kind: WeaponAddonKind) -> bool {
    self.addon_flags & kind.get_flag() != 0
  }
}
