use xrf_game_overlay::OverlayImage;
use xrf_game_save::SaveListing;

/// A save as a listing answers it: its listing and, when the listing was asked with pictures, its thumbnail decoded,
/// `None` for a save with none or whose thumbnail did not decode.
#[derive(Debug)]
pub struct GameSaveEntry {
  pub listing: SaveListing,
  pub thumbnail: Option<OverlayImage>,
}
