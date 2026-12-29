use xrf_error::{XrfError, XrfResult};

use crate::graph::level_id::LevelId;
use crate::patrol::game_patrol::GamePatrol;
use crate::patrol::game_patrol_link::GamePatrolLink;
use crate::patrol::game_patrol_point::GamePatrolPoint;

/// Builder of a [`GamePatrol`], checked and named when [`crate::GamePatrols::add`] takes it.
///
/// Points are numbered from 0 in the order added. Links are added in any order, and those out of one point keep the
/// order they were added in.
#[derive(Clone, Debug)]
pub struct GamePatrolBuilder {
  level: LevelId,
  points: Vec<GamePatrolPoint>,
  links: Vec<AddedLink>,
}

/// Link with the point it leaves, until links are grouped by point.
#[derive(Clone, Copy, Debug)]
struct AddedLink {
  from: u32,
  link: GamePatrolLink,
}

impl GamePatrolBuilder {
  /// Starts a patrol on `level` without points.
  pub const fn new(level: LevelId) -> Self {
    Self {
      level,
      points: Vec::new(),
      links: Vec::new(),
    }
  }

  pub fn add_point(&mut self, point: GamePatrolPoint) {
    self.points.push(point);
  }

  /// Adds a one-way link out of point `from`.
  pub fn add_link(&mut self, from: u32, link: GamePatrolLink) {
    self.links.push(AddedLink { from, link });
  }

  /// Checks what was added and builds the patrol, which errors call `name`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first point at no finite place, or link that joins no point or has no finite weight
  /// from 0.
  pub(super) fn build(self, name: &str) -> XrfResult<GamePatrol> {
    let Self {
      level,
      points,
      links: added,
    } = self;
    let count: usize = points.len();

    if let Some(index) = points.iter().position(|point| !point.position.is_finite()) {
      return Err(XrfError::invalid(format!(
        "Patrol '{name}' has point {index} at no finite place"
      )));
    }

    let mut links: Vec<Vec<GamePatrolLink>> = vec![Vec::new(); count];

    for AddedLink { from, link } in added {
      let GamePatrolLink { to, weight } = link;

      if from as usize >= count || to as usize >= count {
        return Err(XrfError::invalid(format!(
          "Patrol '{name}' links point {from} to {to}, but has {count} points"
        )));
      }

      if !weight.is_finite() || weight < 0.0 {
        return Err(XrfError::invalid(format!(
          "Patrol '{name}' links point {from} to {to} with weight {weight}, not a finite one from 0"
        )));
      }

      links[from as usize].push(link);
    }

    Ok(GamePatrol { level, points, links })
  }
}
