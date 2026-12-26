use xrf_game_save::SaveListing;

/// Answer to a listing: an entry per save, newest first, or the reason it failed.
pub type GameSavesListed<T = SaveListing> = Result<Vec<T>, String>;
