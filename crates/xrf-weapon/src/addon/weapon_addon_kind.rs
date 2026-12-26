use serde::Serialize;

/// Kind of a weapon addon; a weapon carries at most one of each.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WeaponAddonKind {
  Scope,
  Silencer,
  GrenadeLauncher,
}

impl WeaponAddonKind {
  /// Returns the kind's bit in the attached-addon flags of spawns and saves (`CSE_ALifeItemWeapon::EWeaponAddonState`).
  pub fn get_flag(self) -> u8 {
    match self {
      Self::Scope => 1,
      Self::GrenadeLauncher => 2,
      Self::Silencer => 4,
    }
  }
}
