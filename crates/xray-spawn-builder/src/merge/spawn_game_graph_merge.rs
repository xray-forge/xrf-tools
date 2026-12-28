use xray_spawn::SpawnGraphsChunk;

use crate::merge::spawn_skipped_connection::SpawnSkippedConnection;

/// Merged game graph of a game spawn, with the connections left out.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnGameGraphMerge {
  pub graph: SpawnGraphsChunk,
  pub skipped: Vec<SpawnSkippedConnection>,
}
