/// Id of a game graph vertex (`GameGraph::_GRAPH_ID`), a 16-bit index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GameVertexId(pub u16);

impl GameVertexId {
  /// Returns the vertex index.
  pub(crate) fn get_index(self) -> usize {
    usize::from(self.0)
  }
}
