use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// Where something of a weapon's hud stands, and how it is turned.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponHudTransform {
  /// Right, up and ahead.
  #[field(default = "0, 0, 0", unit = "metres")]
  pub position: Vec3,
  /// Heading, pitch and bank.
  #[field(default = "0, 0, 0", unit = "degrees")]
  pub orientation: Vec3,
}
