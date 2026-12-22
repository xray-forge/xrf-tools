use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// Where a creature on its way last got on, which tells one held up from one walking (Unreal
/// `UPathFollowingComponent`'s block detection).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct PathProgress {
  /// Engine-space position it was at.
  pub position: Vec3,
  /// Tick at which it was there.
  #[archived(required)]
  pub since: u64,
}
