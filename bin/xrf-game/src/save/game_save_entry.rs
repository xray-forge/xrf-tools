use xrf_game_save::SaveListing;
use xrf_game_ui::UiSavesThumbnail;

/// A save as a listing answers it: its listing and, when the listing was asked with pictures, its thumbnail decoded,
/// `None` for a save with none or whose thumbnail did not decode.
#[derive(Debug)]
pub(crate) struct GameSaveEntry {
  pub(crate) listing: SaveListing,
  pub(crate) thumbnail: Option<UiSavesThumbnail>,
}
