use xrf_game_definition::Definition;
use xrf_game_graph::{GamePatrolBuilder, GamePatrolLink, LevelId};

use crate::spawn::patrol::patrol_kind::PatrolKind;
use crate::spawn::patrol::patrol_point_definition::PatrolPointDefinition;

/// Points of a level that creatures walk between, look at or start on.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = PatrolKind)]
pub struct PatrolDefinition {
  /// Points of the patrol. A squad that starts on it starts on the first.
  pub points: Vec<PatrolPointDefinition>,
}

impl PatrolDefinition {
  /// Creates the patrol on `level`, its points numbered from 0.
  pub(crate) fn create_patrol(&self, level: LevelId) -> GamePatrolBuilder {
    let mut patrol: GamePatrolBuilder = GamePatrolBuilder::new(level);

    for (from, point) in (0..).zip(&self.points) {
      patrol.add_point(point.create_point());

      for (index, link) in point.links.iter().enumerate() {
        patrol.add_link(
          from,
          GamePatrolLink {
            to: link.saturating_sub(1),
            weight: point
              .link_weights
              .get(index)
              .copied()
              .unwrap_or(PatrolPointDefinition::DEFAULT_WEIGHT),
          },
        );
      }
    }

    patrol
  }
}
