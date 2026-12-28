use std::fmt::{self, Display, Formatter};

use xrf_error::XrfResult;
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

/// Id of a world graph vertex: its place in the order the graph was built in.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GraphVertexId(u32);

impl GraphVertexId {
  /// Creates the id of the vertex added at `index`.
  pub const fn of_index(index: u32) -> Self {
    Self(index)
  }

  /// Returns the vertex's position in the graph.
  pub const fn get_index(self) -> usize {
    self.0 as usize
  }
}

impl StateSerialize for GraphVertexId {
  /// Writes the number alone.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    u32::read(reader).map(Self)
  }
}

impl Display for GraphVertexId {
  /// Formats the number alone.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    self.0.fmt(formatter)
  }
}
