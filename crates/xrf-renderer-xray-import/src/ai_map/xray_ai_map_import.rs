use xray_level::{LevelAiHeader, LevelAiNode, LevelAiNodes};
use xrf_renderer_contract::{RenderAiMapNode, RenderLevelAiMap};

/// Imports a level's AI map for the renderer's debug views.
pub struct XrayAiMapImport;

impl XrayAiMapImport {
  /// Converts the `nodes` packed over the grid of `header`, whose rows run against the renderer's `z`.
  pub fn import(header: &LevelAiHeader, nodes: &LevelAiNodes) -> RenderLevelAiMap {
    let row_length: u32 = header.get_row_length();

    RenderLevelAiMap {
      min_x: header.bounds.min.x,
      min_z: -(header.bounds.min.z + row_length.saturating_sub(1) as f32 * header.size),
      cell_size: header.size,
      row_length,
      column_length: header.get_column_length(),
      floor: header.bounds.min.y,
      height: header.size_y,
      nodes: nodes
        .iter_nodes()
        .map(|node: LevelAiNode| RenderAiMapNode {
          cell: Self::reverse_row(node.packed_xz, row_length),
          height: node.packed_y,
          high_cover: Self::pack_cover(node.high_cover),
          low_cover: Self::pack_cover(node.low_cover),
          missing_links: (0..4)
            .filter(|side| node.links[*side] >= header.count)
            .fold(0u8, |missing, side| missing | (1 << side)),
        })
        .collect(),
    }
  }

  /// Returns the packed `cell` at the same place of its row counted from the other end.
  fn reverse_row(cell: u32, row_length: u32) -> u32 {
    // A damaged file's cell may be past its grid, or the grid have no rows. The renderer leaves such a cell out.
    cell
      .checked_rem(row_length)
      .and_then(|along| (cell - along).checked_add(row_length - 1 - along))
      .unwrap_or(cell)
  }

  /// Packs a node's cover in four directions into four bits each, the first in the lowest.
  fn pack_cover(cover: [u8; 4]) -> u16 {
    cover
      .iter()
      .zip([0, 4, 8, 12])
      .fold(0, |packed, (value, shift)| packed | (u16::from(*value & 0xF) << shift))
  }
}
