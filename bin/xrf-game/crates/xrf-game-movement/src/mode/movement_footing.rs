use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::mode::walk_pace::WalkPace;

/// Ground and motion of the walking actor after a step.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct MovementFooting {
  /// Feet in engine space, exactly as the physics left them, which a load restores.
  pub feet: Vec3,
  /// Game material id of the ground in `gamemtl.xr`; `None` in the air.
  pub ground_material: Option<u16>,
  /// Passable game material the body stands in, such as water or bushes; `None` outside any.
  pub passable_material: Option<u16>,
  pub pace: WalkPace,
  /// Ground speed in metres per second.
  pub speed: f32,
}
