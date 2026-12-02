use xrf_math::glam::Vec3;

use crate::actor::physics_ground::PhysicsGround;

/// Actor position and ground after a move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicsActorState {
  /// Bottom of the capsule.
  pub feet: Vec3,
  pub ground: PhysicsGround,
  /// Game material id (from `gamemtl.xr`) under the feet; `None` in the air or on untagged ground.
  pub ground_material: Option<u16>,
}
