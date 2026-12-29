use crate::graph::level_id::LevelId;
use crate::patrol::game_patrol_link::GamePatrolLink;
use crate::patrol::game_patrol_point::GamePatrolPoint;

/// Patrol path (`CPatrolPath`): its points in order, and the links from each to the points that follow it.
///
/// [`crate::GamePatrolBuilder`] builds it, and it never changes.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePatrol {
  pub(super) level: LevelId,
  pub(super) points: Vec<GamePatrolPoint>,
  /// Links out of each point, by point index; as long as `points`.
  pub(super) links: Vec<Vec<GamePatrolLink>>,
}

impl GamePatrol {
  /// Returns the level that every point lies on.
  pub const fn get_level(&self) -> LevelId {
    self.level
  }

  pub fn get_points(&self) -> &[GamePatrolPoint] {
    &self.points
  }

  /// Returns point `index`, if the patrol has it.
  pub fn get_point(&self, index: u32) -> Option<&GamePatrolPoint> {
    self.points.get(usize::try_from(index).ok()?)
  }

  /// Returns the links out of point `index`, or none for a point that it lacks.
  pub fn get_links(&self, index: u32) -> &[GamePatrolLink] {
    usize::try_from(index)
      .ok()
      .and_then(|index| self.links.get(index))
      .map_or(&[], Vec::as_slice)
  }
}
