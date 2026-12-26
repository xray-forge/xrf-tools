use xrf_item::VANILLA_ICON_CELL_SIZE;
use xrf_renderer_contract::{RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING, RenderTextureFiltering};

/// Quality of an icon, independent of the renderer's viewport settings.
///
/// The default is the best available, because an icon is drawn once and then only shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconQuality {
  /// Pixels per cell side.
  pub density: u32,
  /// Filtering of the model's textures.
  pub texture_filtering: RenderTextureFiltering,
  /// Level of detail the textures load at, 0 to 4, where 0 is full size (`RenderSettings::texture_lod`).
  pub texture_lod: u32,
}

impl IconQuality {
  /// Densities offered: the game's own cell size and multiples of it.
  pub const DENSITIES: [u32; 3] = [
    VANILLA_ICON_CELL_SIZE,
    VANILLA_ICON_CELL_SIZE * 2,
    Self::DEFAULT_DENSITY,
  ];

  /// Default density: 4 times the game's own, which is more than a cell takes on a 4K screen.
  pub const DEFAULT_DENSITY: u32 = VANILLA_ICON_CELL_SIZE * 4;

  /// Texture level of detail for full-size textures.
  pub const FULL_TEXTURE_LOD: u32 = 0;

  /// Creates the default quality with another density.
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
