use std::sync::Arc;

use xrf_game_graph::{LevelId, WorldGraph};
use xrf_renderer_contract::RenderOverlay;

/// Game graph overlays of one graph level, kept because the graph never changes during a game.
pub(crate) struct GameDrawnGraph {
  /// Graph level.
  pub(crate) level: LevelId,
  /// Source graph, identified by allocation.
  pub(crate) graph: Arc<WorldGraph>,
  pub(crate) overlays: Vec<RenderOverlay>,
}

impl GameDrawnGraph {
  /// Returns whether these overlays are for graph level `level` of `graph`.
  pub(crate) fn is_of(&self, level: LevelId, graph: &Arc<WorldGraph>) -> bool {
    self.level == level && Arc::ptr_eq(&self.graph, graph)
  }
}
