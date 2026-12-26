use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// Offset of the hands from their placement.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponHudOffset {
  /// Offset to the right, up and ahead.
  #[field(default = "0, 0, 0", unit = "metres")]
  pub position: Vec3,
  /// Rotation about the right, up and ahead axes.
  #[field(default = "0, 0, 0", unit = "radians")]
  pub rotation: Vec3,
}
