use xrf_game_overlay::OverlayImage;
use xrf_game_save::SaveListing;

use crate::save::game_save_thumbnail::GameSaveThumbnail;

/// A save as the saves window lists it: its listing and its thumbnail decoded, `None` for a save with none or whose
/// thumbnail did not decode.
#[derive(Debug)]
pub(crate) struct GameSaveEntry {
  pub(crate) listing: SaveListing,
  pub(crate) thumbnail: Option<OverlayImage>,
}

impl From<SaveListing> for GameSaveEntry {
  /// Makes the entry of `listing`, with its thumbnail decoded where it has one that decodes; one that does not is
  /// logged and left out, its row still listed.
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
