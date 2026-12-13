use xrf_game_objects::Archived;
use xrf_math::glam::Vec3;

/// Where a creature stood at the last step, the speed of its next step measured from it.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct CreatureStride {
  pub position: Vec3,
  /// The registry's teleport count then: a change means the creature was placed, not moved.
  pub teleports: u64,
}
