use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Living online creature to gather into a crowd.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrowdMember {
  pub id: ObjectId,
  /// Engine-space velocity of its body at the last tick in m/s.
  pub velocity: Vec3,
  pub is_player: bool,
}
