use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

/// Point locomotion moves an object toward this step, written by navigation (Mass `FMassMoveTargetFragment`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveTarget {
  /// Engine-space position to move toward.
  pub position: Vec3,
  /// Speed in metres a second.
  pub speed: f32,
  /// Level graph node at the target, which the object's place takes.
  pub level_vertex: u32,
}

impl StateDigest for MoveTarget {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      position,
      speed,
      level_vertex,
    } = self;

    position.digest(hasher);
    speed.digest(hasher);
    level_vertex.digest(hasher);
  }
}
