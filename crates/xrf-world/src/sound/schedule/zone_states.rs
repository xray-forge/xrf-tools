use xray_spawn::SpawnId;

use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::object_motion_pose::ObjectMotionPose;

/// State of a level's zones this frame, which their sounds follow: campfire switching, slow mode and object motions.
pub(crate) trait ZoneStates {
  /// Returns the state of the campfire spawned as object `id`, on the campfires' own clock.
  fn get_campfire(&mut self, id: SpawnId) -> CampfireFrame;

  /// Returns whether slow mode stops the idle of the zone spawned as object `id` (`o_switch_2_slow`).
  fn is_idle_stopped(&self, id: SpawnId) -> bool;

  /// Returns the pose of `motion` in engine space with its speed; `None` while it is read or if it cannot be, which
  /// leaves the zone at its spawn.
  fn get_pose(&mut self, motion: &str) -> Option<ObjectMotionPose>;
}
