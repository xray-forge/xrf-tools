use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING, RenderTextureFiltering, RenderTextureQuality};
use xrf_setting_schema::SettingSchema;

use crate::game_item_picture_source::GameItemPictureSource;

/// Source of items' inventory pictures, and the quality of those drawn from models.
///
/// The quality is independent of the world's view: a picture is drawn once and kept, so it costs no frame time.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameItemPictureSettings {
  /// Source of an item's picture when its tree gives it only a place on the inventory sheet, either that sheet or the
  /// item's model.
  pub source: GameItemPictureSource,
  /// Most pixels a picture has per side of an inventory cell; X-Ray's sheet has 50. It does not change the size on
  /// screen.
  #[setting(min = 8, max = 400, none = "as many as the screen shows")]
  pub density: Option<u32>,
  /// Texture filtering of a drawn model.
  pub texture_filtering: RenderTextureFiltering,
  /// Largest size the textures of a drawn model are loaded at.
  pub texture_quality: RenderTextureQuality,
}

impl GameItemPictureSettings {
  /// Returns the pixels a picture has across a cell that covers `shown` screen pixels.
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
      texture_quality: RenderTextureQuality::Full,
    }
  }
}
