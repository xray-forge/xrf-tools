use crate::host::level::ai_map::render_ai_map_node::RenderAiMapNode;

/// AI map of a level (`level.ai`) in engine coordinates, with its nodes sorted by cell as the file stores them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderLevelAiMap {
  /// Lowest `x` and `z` of the grid, the corner of cell 0.
  pub min_x: f32,
  pub min_z: f32,
  pub cell_size: f32,
  /// Cells along `z`, which is the row length of a packed cell, and cells along `x` in `column_length`.
  pub row_length: u32,
  pub column_length: u32,
  /// Height of a node stored as 0, and the extent above it in `height`, reached at 65535.
  pub floor: f32,
  pub height: f32,
  pub nodes: Vec<RenderAiMapNode>,
}
