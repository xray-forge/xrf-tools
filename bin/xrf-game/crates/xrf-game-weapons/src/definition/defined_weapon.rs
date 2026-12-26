use xrf_weapon::WeaponAddons;

use crate::definition::weapon_definition::WeaponDefinition;

/// Firearm definition with its ammo and addon items resolved to config sections.
#[derive(Clone, Debug, PartialEq)]
pub struct DefinedWeapon {
  pub definition: WeaponDefinition,
  /// Ammo sections the weapon takes. A new weapon is loaded with the first.
  pub ammo_classes: Vec<String>,
  /// Addons the weapon takes, and the model bones they show.
  pub addons: WeaponAddons,
}
