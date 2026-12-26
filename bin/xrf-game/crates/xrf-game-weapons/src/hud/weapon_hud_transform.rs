use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// Position and rotation of a part of a weapon's hud.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponHudTransform {
  /// Position to the right, up and ahead.
  #[field(default = "0, 0, 0", unit = "metres")]
  pub position: Vec3,
  /// Heading, pitch and bank.
  #[field(default = "0, 0, 0", unit = "degrees")]
  pub orientation: Vec3,
}
