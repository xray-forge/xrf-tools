use std::sync::Arc;

use xrf_game_graph::GameGraph;
use xrf_renderer_contract::RenderOverlay;

/// Game graph overlays for one graph level; the graph never changes during a game, so they are kept until the level or
/// graph changes.
pub(crate) struct GameDrawnGraph {
  /// Graph level.
  pub(crate) level: u8,
  /// Source graph, identified by allocation.
  pub(crate) graph: Arc<GameGraph>,
  pub(crate) overlays: Vec<RenderOverlay>,
}

impl GameDrawnGraph {
  /// Returns whether these overlays are for graph level `level` of `graph`.
  pub(crate) fn is_of(&self, level: u8, graph: &Arc<GameGraph>) -> bool {
    self.level == level && Arc::ptr_eq(&self.graph, graph)
  }
}
