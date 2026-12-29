use xrf_game_objects::EntityName;
use xrf_weapon::WeaponAddons;

use crate::definition::weapon_definition::WeaponDefinition;

/// Firearm definition with its ammo and addons resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct DefinedWeapon {
  pub definition: WeaponDefinition,
  /// Entities of the ammo the weapon takes. A new weapon is loaded with the first.
  pub ammo_classes: Vec<EntityName>,
  /// Addons the weapon takes, and the model bones they show.
  pub addons: WeaponAddons,
}
