use xrf_math::glam::Vec3;

/// The walking player leaving the ground in a jump.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementJump {
  /// Feet in engine space where the jump began.
  pub feet: Vec3,
  /// Game material id in `gamemtl.xr` jumped from: the passable one the body stood in, else the ground's; `None` where
  /// neither had one.
  pub material: Option<u16>,
}
