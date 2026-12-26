use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::scene::render_terrain_tiling::RenderTerrainTiling;

/// Layout of the detail textures on a level's terrain.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderTerrainSettings {
  /// Tiling method of the detail textures; the other fields shape hex tiling only.
  pub tiling: RenderTerrainTiling,
  /// Density of the hexagon grid; higher makes smaller hexagons.
  ///
  /// At 2 the hexagon corners are about a seventh of a detail's repeat apart, small enough to scatter fine repeated
  /// features instead of moving whole rows of them.
  #[setting(min = 0.25, max = 8)]
  pub scale: f32,
  /// Largest turn of each copy, where 1 is up to half a turn either way.
  ///
  /// Details have light and shade painted in, which turns with them, so even 0.2 can mottle the ground with hexagons
  /// lit from different sides.
  #[setting(min = 0, max = 1)]
  pub rotation: f32,
  /// Sharpness of the seams between copies; lower blends them wider and blurrier, higher keeps each copy whole. The hex
  /// tiling demo uses 7.
  #[setting(min = 1, max = 32)]
  pub sharpness: f32,
}

impl Default for RenderTerrainSettings {
  /// Returns the engines' plain repeat, with settings for hex tiling: small, unturned hexagons blended as in its demo.
  fn default() -> Self {
    Self {
      tiling: RenderTerrainTiling::Engine,
      scale: 2.0,
      rotation: 0.0,
      sharpness: 7.0,
    }
  }
}

impl RenderTerrainSettings {
  /// Returns whether the detail textures use hex tiling.
  pub fn is_hex_tiled(&self) -> bool {
    self.tiling == RenderTerrainTiling::HexTiling
  }
}
