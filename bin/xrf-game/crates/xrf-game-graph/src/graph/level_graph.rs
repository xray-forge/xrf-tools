use xrf_error::XrfResult;
use xrf_game_serialization::{StateEncoder, StateKeys, StateReadMode, StateReader, StateSerialize};

use crate::graph::level_graph_vertex::LevelGraphVertex;

/// Part of the world graph on one level, as the level's own file holds it. It names no other level, so the file stays
/// as it is when another level is added or changes.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct LevelGraph {
  pub vertices: Vec<LevelGraphVertex>,
}

impl LevelGraph {
  /// Extension of the file of a level's graph.
  pub const FILE_EXTENSION: &'static str = "graph";

  /// Returns the bytes of the graph's file.
  ///
  /// # Errors
  ///
  /// Returns an error when the graph does not encode.
  pub fn encode(&self) -> XrfResult<Vec<u8>> {
    let keys: StateKeys<'_> = StateKeys::default();
    let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

    self.write(&mut encoder);
    encoder.finish()
  }

  /// Reads the graph of the file `bytes`. [`crate::WorldGraphBuilder`] checks what it holds.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no level graph.
  pub fn decode(bytes: &[u8]) -> XrfResult<Self> {
    StateReader::new(bytes, StateReadMode::Strict, &StateKeys::default())?.read_whole()
  }
}
