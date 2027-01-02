/// AI map node, as the debug views show it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RenderAiMapNode {
  /// Packed cell, `x * row_length + z`.
  pub cell: u32,
  /// Height within the map's extent, from 0 at its floor to 65535 at its top.
  pub height: u16,
  /// Standing cover, and crouching cover in `low_cover`: four directions of four bits each (0 to 15). The views show
  /// their mean.
  pub high_cover: u16,
  pub low_cover: u16,
  /// Sides without a neighbour, one bit each in the lowest four. The views show their count.
  pub missing_links: u8,
}
