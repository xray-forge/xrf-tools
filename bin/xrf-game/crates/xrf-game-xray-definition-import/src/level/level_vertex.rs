use xray_spawn::GraphVertex;

/// Vertex of the whole game's graph with its place in the graph of its level.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LevelVertex<'a> {
  pub(crate) vertex: &'a GraphVertex,
  /// Index among the vertices of its level.
  pub(crate) place: u32,
}
