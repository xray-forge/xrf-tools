use xrf_spawn::Patrol;

use crate::patrol::game_patrol_link::GamePatrolLink;
use crate::patrol::game_patrol_point::GamePatrolPoint;

/// Patrol path (`CPatrolPath`): its points in order, and the links from each to the points that follow it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GamePatrol {
  pub points: Vec<GamePatrolPoint>,
  /// Links out of each point, by point index; as long as `points`.
  pub links: Vec<Vec<GamePatrolLink>>,
}

impl GamePatrol {
  /// Reads a spawn patrol, dropping a link from or to a point that it lacks.
  pub fn of_spawn(patrol: &Patrol) -> Self {
    let points: Vec<GamePatrolPoint> = patrol.points.iter().map(GamePatrolPoint::of_spawn).collect();
    let mut links: Vec<Vec<GamePatrolLink>> = vec![Vec::new(); points.len()];

    for link in &patrol.links {
      let Some(from) = usize::try_from(link.index).ok().and_then(|index| links.get_mut(index)) else {
        continue;
      };

      from.extend(
        link
          .links
          .iter()
          .filter(|(to, _)| usize::try_from(*to).is_ok_and(|to| to < points.len()))
          .map(|(to, weight)| GamePatrolLink {
            to: *to,
            weight: *weight,
          }),
      );
    }

    Self { points, links }
  }

  /// Returns the links out of point `index`, or none for a point that it lacks.
  pub fn get_links(&self, index: u32) -> &[GamePatrolLink] {
    usize::try_from(index)
      .ok()
      .and_then(|index| self.links.get(index))
      .map_or(&[], Vec::as_slice)
  }
}
