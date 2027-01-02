use crate::host::level::ai_map::render_ai_map_node::RenderAiMapNode;

/// AI map of a level: a grid of square cells on the ground, and the nodes that stand in them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderLevelAiMap {
  /// Centre of cell 0, whose `x` and `z` are the lowest.
  pub min_x: f32,
  pub min_z: f32,
  pub cell_size: f32,
  /// Cells along `z`, which is the row length of a packed cell, and cells along `x` in `column_length`.
  pub row_length: u32,
  pub column_length: u32,
  /// Height of a node stored as 0, and the extent above it in `height`, reached at 65535.
  pub floor: f32,
  pub height: f32,
  /// Nodes, those of one cell side by side.
  pub nodes: Vec<RenderAiMapNode>,
}
