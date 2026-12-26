/// AI map node, as the debug views show it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RenderAiMapNode {
  /// Packed cell, `x * row_length + z`.
  pub cell: u32,
  /// Height within the map's extent, from 0 at its floor to 65535 at its top.
  pub height: u16,
  /// Standing cover, and crouching cover in `low_cover`: four directions of four bits each (0 to 15), the first in the
  /// lowest bits.
  pub high_cover: u16,
  pub low_cover: u16,
  /// Sides without a neighbour, one bit each from the lowest: left, forward, right, back.
  pub missing_links: u8,
}
