use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;

use crate::data::generic::stored_id::StoredId;

/// Id of a game graph vertex, its index in the graph (`GameGraph::_GRAPH_ID`).
///
/// Wider than the 16 bits a spawn file stores, which only the file's readers and writers convert.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct GameVertexId(pub u32);

impl GameVertexId {
  /// Id of an object or a patrol point not placed on the graph.
  pub const NONE: Self = Self(StoredId::NONE);

  /// Returns the id a spawn file stores as `id`.
  pub(crate) fn of_stored(id: u16) -> Self {
    Self(StoredId::widen(id))
  }

  /// Returns the vertex's index in the graph.
  pub fn get_index(self) -> usize {
    self.0 as usize
  }

  /// Returns the id in a whole graph of a vertex numbered within its level, whose vertices start at `first`.
  /// [`Self::NONE`] stays itself.
  pub fn offset_by(self, first: Self) -> Self {
    Self(self.0.saturating_add(first.0))
  }

  /// Returns the value a spawn file stores for the id.
  ///
  /// # Errors
  ///
  /// Returns an error for an id the file's 16 bits cannot hold.
  pub(crate) fn to_stored(self) -> XrfResult<u16> {
    StoredId::narrow(self.0, "Game vertex id")
  }
}

impl Default for GameVertexId {
  /// Returns [`Self::NONE`], as zero is the first vertex's id.
  fn default() -> Self {
    Self::NONE
  }
}

impl Display for GameVertexId {
  /// Writes the number alone.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    self.0.fmt(formatter)
  }
}

#[cfg(test)]
mod tests {
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn numbers_a_levels_vertex_in_the_whole_graph() {
    assert_eq!(GameVertexId(3).offset_by(GameVertexId(40)), GameVertexId(43));
    assert_eq!(GameVertexId::NONE.offset_by(GameVertexId(40)), GameVertexId::NONE);
  }
}
