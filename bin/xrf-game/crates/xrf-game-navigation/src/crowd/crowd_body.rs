use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::NavigationLocation;

use crate::crowd::crowd_stance::CrowdStance;

/// Body as others meet it (Detour `dtCrowdAgent`): an upright cylinder on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrowdBody {
  pub id: ObjectId,
  /// Engine-space position of the feet.
  pub position: Vec3,
  /// Ground the body stands on; `None` off the level's mesh.
  pub location: Option<NavigationLocation>,
  /// Engine-space velocity of the last tick in m/s.
  pub velocity: Vec3,
  pub radius: f32,
  pub stance: CrowdStance,
  /// Creature whose id decides who gives way, the lowest first: this one, or the one it makes way for.
  pub rank: ObjectId,
}

impl CrowdBody {
  /// Speed in m/s under which a body counts as still.
  const STILL_SPEED: f32 = 0.1;

  /// Returns whether this body keeps its way when it meets `other`, which then goes round it.
  pub(crate) fn keeps_way(&self, other: &Self) -> bool {
    (self.stance, self.rank, self.id) < (other.stance, other.rank, other.id)
  }

  /// Returns whether the body hardly moves.
  pub(crate) fn is_still(&self) -> bool {
    self.velocity.with_y(0.0).length_squared() < Self::STILL_SPEED * Self::STILL_SPEED
  }

  /// Returns the offset to `other` in the level's plane.
  pub(crate) fn measure_to(&self, other: &Self) -> Vec3 {
    (other.position - self.position).with_y(0.0)
  }
}
