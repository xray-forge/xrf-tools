use xrf_game_objects::EntityName;

use crate::definition::weapon_definition::WeaponDefinition;

/// Firearm definition with its ammo resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct DefinedWeapon {
  pub definition: WeaponDefinition,
  /// Entities of the ammo the weapon takes. A new weapon is loaded with the first.
  pub ammo_classes: Vec<EntityName>,
}
