use std::sync::Arc;

use xrf_game_graph::GameGraph;
use xrf_renderer::RenderOverlay;

/// The game graph's overlays as built for one graph level of one graph: the graph never changes during a game, so they
/// are built once a level and kept until another level or graph is shown.
pub(crate) struct GameDrawnGraph {
  /// The graph level they were built for.
  pub level: u8,
  /// The graph they were built from, told apart from another by its allocation.
  pub graph: Arc<GameGraph>,
  pub overlays: Vec<RenderOverlay>,
}

impl GameDrawnGraph {
  /// Whether these overlays were built for graph level `level` of `graph`.
  pub(crate) fn is_of(&self, level: u8, graph: &Arc<GameGraph>) -> bool {
    self.level == level && Arc::ptr_eq(&self.graph, graph)
  }
}
