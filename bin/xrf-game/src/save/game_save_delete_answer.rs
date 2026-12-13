use xrf_game_save::SaveName;

/// Answer to a deletion: the save deleted, or why it was not.
pub(crate) type GameSaveDeleteAnswer = Result<SaveName, String>;
