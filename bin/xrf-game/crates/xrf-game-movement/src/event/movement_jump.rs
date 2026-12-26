use xrf_math::glam::Vec3;

/// Jump of the walking player off the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementJump {
  /// Feet in engine space at the start of the jump.
  pub feet: Vec3,
  /// Game material id in `gamemtl.xr` jumped from: the passable one the body stood in, else the ground's; `None`
  /// without either.
  pub material: Option<u16>,
}
