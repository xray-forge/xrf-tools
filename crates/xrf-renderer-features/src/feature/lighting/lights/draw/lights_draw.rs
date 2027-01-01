use crate::feature::lighting::lights::tiles::light_tile_list::LightTileList;

/// Options of one frame's light draw.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightsDraw {
  /// Tiles of the frame drawn over.
  pub tiles: LightTileList,
  /// Whether the specular is split into the specular target, the pass's second.
  pub is_split: bool,
}
