use serde::Serialize;
use xray_spawn::SpawnGraphsChunk;

/// Counts of the level graph in a spawn file.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpawnGraphReport {
  edges: u32,
  points: u32,
  version: u8,
  vertices: u32,
}

impl SpawnGraphReport {
  pub(crate) fn new(graphs: &SpawnGraphsChunk) -> Self {
    Self {
      edges: graphs.header.edges_count,
      points: graphs.header.points_count,
      version: graphs.header.version,
      vertices: graphs.header.vertices_count,
    }
  }
}
