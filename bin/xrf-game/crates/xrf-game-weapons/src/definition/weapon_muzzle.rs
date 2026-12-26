use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_light::WeaponLight;

/// What a shot leaves at the muzzle of a weapon in the player's hands.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponMuzzle {
  /// The particles of its flame, which follow the muzzle.
  pub flame: Option<String>,
  /// The particles of its smoke, which stay where the shot left them.
  pub smoke: Option<String>,
  /// Its flash; without one it lights nothing.
  pub light: Option<WeaponLight>,
}
