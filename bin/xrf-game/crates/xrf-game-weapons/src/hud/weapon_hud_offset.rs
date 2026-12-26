use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// How far a weapon's hands are moved from where they are placed.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponHudOffset {
  /// Right, up and ahead.
  #[field(default = "0, 0, 0", unit = "metres")]
  pub position: Vec3,
  /// Turns about the axes right, up and ahead.
  #[field(default = "0, 0, 0", unit = "radians")]
  pub rotation: Vec3,
}
