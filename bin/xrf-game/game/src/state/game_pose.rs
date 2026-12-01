use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Where an online object stands after a tick, which presentation draws it at, blended between two ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamePose {
  pub id: ObjectId,
  /// In the engine's space.
  pub position: Vec3,
  /// As its record holds it.
  pub direction: Vec3,
  /// What holds it, a box or a creature, none for an object standing on its own.
  pub holder: Option<ObjectId>,
  /// How many times it was placed rather than walked (`ObjectRegistry::get_placements`): a count that moved between
  /// two frames says it was placed at this frame's place, not moved there.
  pub placements: u64,
}
