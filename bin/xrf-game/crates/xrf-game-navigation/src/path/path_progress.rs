use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// Last progress of a creature on its way, which tells a blocked one from a walking one (Unreal
/// `UPathFollowingComponent`'s block detection).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct PathProgress {
  /// Engine-space position at that time.
  pub position: Vec3,
  /// Tick at which the creature was there.
  #[archived(required)]
  pub since: u64,
}
