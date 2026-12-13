use xrf_game_objects::Archived;
use xrf_math::glam::Vec3;

use crate::mode::walk_pace::WalkPace;

/// Ground and motion of the walking actor after a step, used for footsteps; its feet are exactly where the physics left
/// the actor, where a load stands it again.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct MovementFooting {
  /// Feet in engine space.
  pub feet: Vec3,
  /// Ground game material id in `gamemtl.xr`; `None` in the air.
  pub ground_material: Option<u16>,
  /// Passable game material the body stands in, such as water or bushes; `None` outside any.
  pub passable_material: Option<u16>,
  pub pace: WalkPace,
  /// Ground speed in metres per second.
  pub speed: f32,
}
