use xrf_game_save::SaveListing;

/// Answer to a listing of the saves: an entry for each, newest first, or why they did not list. The console's entry is
/// the save's listing; the saves window's adds its thumbnail.
pub type GameSavesListed<T = SaveListing> = Result<Vec<T>, String>;
