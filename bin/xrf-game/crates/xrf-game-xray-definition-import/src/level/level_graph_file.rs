use xrf_game_graph::LevelGraph;

use crate::level::level_import::LevelImport;

/// Built file of a level's graph, written by an import.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LevelGraphFile {
  /// Path under a tree's `definitions`, with `/` separators.
  pub path: String,
  pub bytes: Vec<u8>,
  /// Number of vertices in the graph.
  pub vertices: usize,
}

impl LevelGraphFile {
  /// Returns the path of the graph of the level `name`.
  pub(crate) fn get_path(name: &str) -> String {
    format!("{}/{name}.{}", LevelImport::DIRECTORY, LevelGraph::FILE_EXTENSION)
  }
}
