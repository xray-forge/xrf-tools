use xrf_game_overlay::OverlayImage;
use xrf_game_save::SaveListing;

use crate::save::game_save_thumbnail::GameSaveThumbnail;

/// Row of the saves window: a save's listing and its decoded thumbnail, `None` when missing or broken.
#[derive(Debug)]
pub(crate) struct GameSaveEntry {
  pub(crate) listing: SaveListing,
  pub(crate) thumbnail: Option<OverlayImage>,
}

impl From<SaveListing> for GameSaveEntry {
  /// Creates the entry of `listing`. A thumbnail that does not decode is logged and left out.
  fn from(listing: SaveListing) -> Self {
    let thumbnail: Option<OverlayImage> = match &listing.summary {
      Ok(summary) if !summary.thumbnail.is_empty() => GameSaveThumbnail::decode(&summary.thumbnail)
        .inspect_err(|reason| log::warn!("Save '{}' shows no thumbnail: {reason}", listing.get_name()))
        .ok(),
      _ => None,
    };

    Self { listing, thumbnail }
  }
}
