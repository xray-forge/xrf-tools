use xrf_game_definition::Definition;
use xrf_weapon::WeaponAddonStatus;

use crate::definition::weapon_addon_fit::WeaponAddonFit;

/// A weapon's place for one kind of addon: it takes what fits, has one built in, or takes none.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct WeaponAddonSlotDefinition {
  /// Whether the weapon comes with one that never leaves it.
  #[field(default = false)]
  pub is_built_in: bool,
  /// The items that fit, of which it carries one at most.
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
