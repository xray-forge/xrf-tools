use xrf_game_definition::Definition;
use xrf_weapon::WeaponAddonStatus;

use crate::definition::weapon_addon_fit::WeaponAddonFit;

/// Slot of a weapon for one kind of addon. It takes fitting items, has an addon built in, or takes none.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct WeaponAddonSlotDefinition {
  /// Whether the addon is built in and never leaves the weapon.
  #[field(default = false)]
  pub is_built_in: bool,
  /// Items that fit. The weapon carries one of them at most.
  pub fits: Vec<WeaponAddonFit>,
}

impl WeaponAddonSlotDefinition {
  pub const fn get_status(&self) -> WeaponAddonStatus {
    if self.is_built_in {
      WeaponAddonStatus::Permanent
    } else if self.fits.is_empty() {
      WeaponAddonStatus::Disabled
    } else {
      WeaponAddonStatus::Attachable
    }
  }
}
