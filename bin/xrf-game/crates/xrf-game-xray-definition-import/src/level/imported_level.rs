use xrf_game_definition::WrittenDefinition;
use xrf_game_graph::LevelGraph;

/// Level of a spawn with its own graph.
#[derive(Debug)]
pub(crate) struct ImportedLevel {
  pub(crate) definition: WrittenDefinition,
  pub(crate) graph: LevelGraph,
}
