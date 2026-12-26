use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_light::WeaponLight;

/// Effects of a shot at the muzzle of a weapon in the player's hands.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponMuzzle {
  /// Particles of the flame, which follow the muzzle.
  pub flame: Option<String>,
  /// Particles of the smoke, which stay where the shot left them.
  pub smoke: Option<String>,
  /// Flash of the shot. Without one the shot lights nothing.
  pub light: Option<WeaponLight>,
}
