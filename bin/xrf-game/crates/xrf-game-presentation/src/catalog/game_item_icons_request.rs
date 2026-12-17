use xrf_game_settings::{GameItemPictureSource, GameSettings};

/// How items' pictures are asked to look: another starts them over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GameItemIconsRequest {
  /// The most pixels a cell of a picture spans.
  pub(crate) density: u32,
  pub(crate) source: GameItemPictureSource,
  /// The quality the renderer draws models' textures at, which a drawn picture shows.
  pub(crate) texture_lod: u32,
}

impl GameItemIconsRequest {
  /// What `settings` ask of pictures drawn at `shown` pixels of the screen a cell.
  pub(crate) fn new(settings: &GameSettings, shown: u32) -> Self {
    Self {
      density: settings.interface.get_item_density(shown),
      source: settings.interface.item_pictures,
      texture_lod: settings.render.texture_lod,
    }
  }
}
