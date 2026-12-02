use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Online object pose after a tick, which presentation draws blended between two ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamePose {
  pub id: ObjectId,
  /// Position in engine space.
  pub position: Vec3,
  /// Direction as the record holds it.
  pub direction: Vec3,
  /// Holder, a box or creature; `None` for a free-standing object.
  pub holder: Option<ObjectId>,
  /// Teleport count (`ObjectRegistry::get_teleports`); a change between two frames means the object was placed, not
  /// moved.
  pub teleports: u64,
}
