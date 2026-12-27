use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

/// Last progress of a creature on its way, which tells a blocked one from a walking one (Unreal
/// `UPathFollowingComponent`'s block detection).
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct PathProgress {
  /// Engine-space position at that time.
  pub position: Vec3,
  /// Tick at which the creature was there.
  #[state(required)]
  pub since: u64,
}
