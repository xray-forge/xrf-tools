use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// A living online creature a crowd is gathered from, as its body last moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrowdMember {
  pub id: ObjectId,
  /// Engine-space velocity its body moved at last tick, in metres a second.
  pub velocity: Vec3,
  pub is_player: bool,
}
