use xrf_renderer_contract::RenderMotionPose;

use crate::level::effects::campfire_frame::CampfireFrame;

/// What a level's zones stand in this frame, which their sounds follow: each campfire's switching, each zone's slow
/// mode and where each object motion has its object.
pub(crate) trait ZoneStates {
  /// The campfire spawned as object `id`, as its switch stands this frame by the campfires' own clock.
  fn get_campfire(&mut self, id: u16) -> CampfireFrame;

  /// Whether the zone spawned as object `id` has its idle stopped this frame by its slow mode (`o_switch_2_slow`).
  fn is_idle_stopped(&self, id: u16) -> bool;

  /// Where `motion` has its object this frame, in engine space, and how fast it goes; none while it is read, or where
  /// it cannot be, which leaves the zone standing where it spawned.
  fn get_pose(&mut self, motion: &str) -> Option<RenderMotionPose>;
}
