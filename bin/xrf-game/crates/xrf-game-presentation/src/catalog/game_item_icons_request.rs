use xrf_game_settings::{GameItemPictureSettings, GameItemPictureSource};
use xrf_icon_renderer::IconQuality;

/// Requested look of items' pictures; a change starts them over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GameItemIconsRequest {
  pub(crate) source: GameItemPictureSource,
  /// Detail of pictures drawn from models; its density also limits the pixels per cell of the tree's own pictures.
  pub(crate) quality: IconQuality,
}

impl GameItemIconsRequest {
  /// Creates the request of `settings` for cells shown at `shown` screen pixels.
  pub(crate) fn new(settings: &GameItemPictureSettings, shown: u32) -> Self {
    Self {
      source: settings.source,
      quality: IconQuality {
        density: settings.get_density(shown),
        texture_filtering: settings.texture_filtering,
        texture_quality: settings.texture_quality,
      },
    }
  }
}
