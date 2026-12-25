use xrf_weapon::WeaponAddons;

use crate::definition::weapon_definition::WeaponDefinition;

/// A firearm's definition, with the items it names found by the config sections the game makes them by.
#[derive(Clone, Debug, PartialEq)]
pub struct DefinedWeapon {
  pub definition: WeaponDefinition,
  /// The ammo sections it takes, the first what a new one is loaded with.
  pub ammo_classes: Vec<String>,
  /// The addons it takes, and the bones of its model they show.
  pub addons: WeaponAddons,
}
