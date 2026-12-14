use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// Point locomotion moves an object toward this step, written by navigation (Mass `FMassMoveTargetFragment`).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct MoveTarget {
  /// Engine-space position to move toward.
  pub position: Vec3,
  /// Speed in metres a second.
  pub speed: f32,
  /// Level graph node at the target, which the object's place takes.
  pub level_vertex: u32,
}
