use serde::Serialize;

/// What an addon is to a weapon, which carries at most one of each.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WeaponAddonKind {
  Scope,
  Silencer,
  GrenadeLauncher,
}

impl WeaponAddonKind {
  /// Its bit in the attached addons a spawn and a save keep of a weapon (`CSE_ALifeItemWeapon::EWeaponAddonState`).
  pub fn get_flag(self) -> u8 {
    match self {
      Self::Scope => 1,
      Self::GrenadeLauncher => 2,
      Self::Silencer => 4,
    }
  }
}
