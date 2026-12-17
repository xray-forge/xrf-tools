use xrf_item::VANILLA_ICON_CELL_SIZE;
use xrf_renderer_contract::{RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING, RenderTextureFiltering};

/// How finely an icon is drawn, whatever the renderer draws its viewports by: the best there is unless asked otherwise,
/// as an icon is drawn once and then only shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconQuality {
  /// Pixels a cell is drawn with on each side.
  pub density: u32,
  /// How the model's textures are sampled.
  pub texture_filtering: RenderTextureFiltering,
  /// How coarsely they load, nought to four, nought as they are stored (`RenderSettings::texture_lod`).
  pub texture_lod: u32,
}

impl IconQuality {
  /// Pixels a cell is offered to be drawn with: what the game's own sheet holds, and multiples of it.
  pub const DENSITIES: [u32; 3] = [
    VANILLA_ICON_CELL_SIZE,
    VANILLA_ICON_CELL_SIZE * 2,
    Self::DEFAULT_DENSITY,
  ];

  /// Pixels a cell is drawn with unless asked otherwise: four times the game's own sheet, more than one spans on a 4K
  /// screen.
  pub const DEFAULT_DENSITY: u32 = VANILLA_ICON_CELL_SIZE * 4;

  /// The textures as they are stored.
  pub const FULL_TEXTURE_LOD: u32 = 0;

  /// The best, at `density` pixels a cell.
  pub fn of_density(density: u32) -> Self {
    Self {
      density,
      ..Self::default()
    }
  }
}

impl Default for IconQuality {
  fn default() -> Self {
    Self {
      density: Self::DEFAULT_DENSITY,
      texture_filtering: RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING,
      texture_lod: Self::FULL_TEXTURE_LOD,
    }
  }
}
