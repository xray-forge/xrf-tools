use xrf_game_definition::DefinitionChoice;
use xrf_weapon::WeaponAddonKind;

/// Addon on a placed weapon.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq)]
pub enum ItemAddon {
  /// Scope.
  Scope,
  /// Silencer.
  Silencer,
  /// Grenade launcher under the barrel.
  GrenadeLauncher,
}

impl ItemAddon {
  /// Every addon.
  pub const ALL: [Self; 3] = [Self::Scope, Self::Silencer, Self::GrenadeLauncher];

  pub const fn get_kind(self) -> WeaponAddonKind {
    match self {
      Self::Scope => WeaponAddonKind::Scope,
      Self::Silencer => WeaponAddonKind::Silencer,
      Self::GrenadeLauncher => WeaponAddonKind::GrenadeLauncher,
    }
  }
}
