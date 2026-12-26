use crate::data::graph::graph_level::GraphLevel;
use crate::data::graph::level_view::spawn_level_graph_point::SpawnLevelGraphPoint;
use crate::data::patrols::patrol::Patrol;

/// Game graph vertices and patrols of one level, with the list of all levels in the graph.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnLevelGraph {
  /// All levels of the graph, each with its offset in the shared world.
  pub levels: Vec<GraphLevel>,
  /// Game vertices of the level.
  pub points: Vec<SpawnLevelGraphPoint>,
  /// Patrols whose first point is on the level, in spawn order.
  pub patrols: Vec<Patrol>,
}

impl SpawnLevelGraph {
  /// Returns the level of the graph named `name`, ignoring case.
  pub fn get_level(&self, name: &str) -> Option<&GraphLevel> {
    self.levels.iter().find(|level| level.name.eq_ignore_ascii_case(name))
  }
}
