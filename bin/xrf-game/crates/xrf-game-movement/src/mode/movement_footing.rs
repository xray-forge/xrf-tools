use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::mode::walk_pace::WalkPace;

/// Ground and motion of the walking actor after a step, used for footsteps.
#[derive(Clone, Copy, Debug, PartialEq)]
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

impl StateDigest for MovementFooting {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      feet,
      ground_material,
      passable_material,
      pace,
      speed,
    } = self;

    feet.digest(hasher);
    ground_material.digest(hasher);
    passable_material.digest(hasher);
    pace.digest(hasher);
    speed.digest(hasher);
  }
}
