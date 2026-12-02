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
  /// How many times it was teleported rather than moved (`ObjectRegistry::get_teleports`): a count that moved between
  /// two frames says it was teleported to this frame's place, not moved there.
  pub teleports: u64,
}
