use crate::save::game_save_entry::GameSaveEntry;

/// Answer to a listing: every save, newest first, or why they did not list.
pub(crate) type GameSavesListed = Result<Vec<GameSaveEntry>, String>;
