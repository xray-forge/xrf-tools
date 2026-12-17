use xrf_game_settings::{GameItemPictureSettings, GameItemPictureSource};
use xrf_icon_renderer::IconQuality;

/// How items' pictures are asked to look: another starts them over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GameItemIconsRequest {
  pub(crate) source: GameItemPictureSource,
  /// How finely those drawn from models are; one the tree holds has at most as many pixels a cell.
  pub(crate) quality: IconQuality,
}

impl GameItemIconsRequest {
  /// What `settings` ask of pictures drawn at `shown` pixels of the screen a cell.
  pub(crate) fn new(settings: &GameItemPictureSettings, shown: u32) -> Self {
    Self {
      source: settings.source,
      quality: IconQuality {
        density: settings.get_density(shown),
        texture_filtering: settings.texture_filtering,
        texture_lod: settings.texture_lod,
      },
    }
  }
}
