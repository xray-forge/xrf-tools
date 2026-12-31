use serde::Serialize;

use crate::config::weapon_config::WeaponConfig;

/// Runtime values of a weapon's attacks: its own, and the second one it may have.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct WeaponAttacks {
  pub(crate) primary: WeaponConfig,
  pub(crate) secondary: Option<WeaponConfig>,
}

impl WeaponAttacks {
  /// Returns the second attack, or the weapon's own.
  pub(crate) fn get(&self, is_secondary: bool) -> Option<&WeaponConfig> {
    if is_secondary {
      self.secondary.as_ref()
    } else {
      Some(&self.primary)
    }
  }

  /// Returns the values of each attack.
  pub(crate) fn list(&self) -> impl Iterator<Item = &WeaponConfig> {
    std::iter::once(&self.primary).chain(&self.secondary)
  }
}
