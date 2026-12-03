use xrf_math::glam::Vec3;

/// The walking player leaving the ground in a jump.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementJump {
  /// Feet in engine space where the jump began.
  pub feet: Vec3,
  /// Ground game material id in `gamemtl.xr` jumped from; `None` where the ground had none.
  pub ground_material: Option<u16>,
}
