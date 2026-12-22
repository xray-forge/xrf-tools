use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::crowd::crowd_stance::CrowdStance;

/// A body as others meet it (Detour `dtCrowdAgent`): an upright cylinder on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrowdBody {
  pub id: ObjectId,
  /// Engine-space position of its feet.
  pub position: Vec3,
  /// Node of the grid under it; `None` off the grid.
  pub level_vertex: Option<u32>,
  /// Engine-space velocity it moved at last, in metres a second.
  pub velocity: Vec3,
  pub radius: f32,
  pub stance: CrowdStance,
  /// The creature whose place in the order of who gives way it has, the lowest id first: its own, or that of the one
  /// it makes way for.
  pub rank: ObjectId,
}

impl CrowdBody {
  /// Speed in metres a second under which a body counts as still.
  const STILL_SPEED: f32 = 0.1;

  /// Whether it keeps its way where it meets `other`, which then goes round it.
  pub(crate) fn keeps_way(&self, other: &Self) -> bool {
    (self.stance, self.rank, self.id) < (other.stance, other.rank, other.id)
  }

  /// Whether it is hardly moving.
  pub(crate) fn is_still(&self) -> bool {
    self.velocity.with_y(0.0).length_squared() < Self::STILL_SPEED * Self::STILL_SPEED
  }

  /// Returns the way to `other` in the level's plane.
  pub(crate) fn measure_to(&self, other: &Self) -> Vec3 {
    (other.position - self.position).with_y(0.0)
  }
}
