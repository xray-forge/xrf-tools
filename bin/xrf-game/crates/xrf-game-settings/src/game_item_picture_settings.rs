use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING, RENDER_TEXTURE_LOD_MOST, RenderTextureFiltering};
use xrf_setting_schema::SettingSchema;

use crate::game_item_picture_source::GameItemPictureSource;

/// Where items' inventory pictures come from and how finely those drawn from models are, whatever the view of the world
/// is drawn at: each is drawn once and kept, so the best costs a moment and no frames.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameItemPictureSettings {
  pub source: GameItemPictureSource,
  /// Most pixels a picture has on each side of an inventory cell, whose size on screen it never changes: X-Ray's sheet
  /// has 50.
  #[setting(min = 8, max = 400, none = "as many as the screen shows")]
  pub density: Option<u32>,
  /// How a drawn model's textures are sampled.
  pub texture_filtering: RenderTextureFiltering,
  /// `texture_lod` for a drawn model, nought to four: how much coarser than stored its textures load.
  #[setting(min = 0, max = RENDER_TEXTURE_LOD_MOST)]
  pub texture_lod: u32,
}

impl GameItemPictureSettings {
  /// The pixels a picture has across a cell drawn over `shown` pixels of the screen.
  pub fn get_density(&self, shown: u32) -> u32 {
    self.density.map_or(shown, |most| most.min(shown))
  }
}

impl Default for GameItemPictureSettings {
  fn default() -> Self {
    Self {
      source: GameItemPictureSource::default(),
      density: None,
      texture_filtering: RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING,
      texture_lod: 0,
    }
  }
}
