use xrf_game_archive::Archived;
use xrf_game_objects::ObjectPlace;
use xrf_math::glam::Vec3;

use crate::navigation::move_goal::MoveGoal;
use crate::navigation::move_status::MoveStatus;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_raycast::NavigationRaycast;

/// A creature's way to its goal and how it stands (Unreal `UPathFollowingComponent`). The way is a straight line for
/// now. A goal source reads its result by its goal (`NavigationStores::get_status`), so no source is named here.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct PathFollower {
  #[archived(required)]
  pub goal: MoveGoal,
  #[archived(required)]
  pub status: MoveStatus,
}

impl PathFollower {
  /// Distance in metres from its goal at which a creature stops: closer, rounding alone would turn it about.
  const STANDING_DISTANCE: f32 = 0.001;

  /// Creates the way to `goal`, not yet judged reached or failed.
  pub fn new(goal: MoveGoal) -> Self {
    Self {
      goal,
      status: MoveStatus::Moving,
    }
  }

  /// Returns the velocity that walks a creature at `place` on toward the goal for `seconds`, never past it, and judges
  /// how the walk stands: reached within the goal's radius, walking on to the goal itself, or failed where `grid` leads
  /// it no further, short of the goal. A failed walk stays failed and asks no velocity; a level without a grid fails
  /// every walk.
  pub fn step(&mut self, place: &ObjectPlace, grid: Option<&NavigationGrid>, seconds: f32) -> Vec3 {
    if self.status == MoveStatus::Failed {
      return Vec3::ZERO;
    }

    self.status = if self.goal.is_reached_at(place.position) {
      MoveStatus::Reached
    } else {
      MoveStatus::Moving
    };

    let offset: Vec3 = self.goal.position - place.position;
    let way: Vec3 = Vec3::new(offset.x, 0.0, offset.z);
    let distance: f32 = way.length();

    if distance <= Self::STANDING_DISTANCE {
      return Vec3::ZERO;
    }

    let velocity: Vec3 = way * (self.goal.speed.min(distance / seconds) / distance);
    let walk: Option<NavigationRaycast> =
      grid.and_then(|grid| grid.raycast(place.position, place.level_vertex, place.position + velocity * seconds));
    let is_stopped: bool = walk.is_none_or(|walk| walk.is_blocked);
    let end: Vec3 = walk.map_or(place.position, |walk| walk.location.position);

    if is_stopped && !self.goal.is_reached_at(end) {
      self.status = MoveStatus::Failed;
    }

    velocity
  }
}
