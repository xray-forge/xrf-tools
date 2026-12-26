use crate::save::game_save_written::GameSaveWritten;

/// Answer to a save: the written save, or the reason it failed.
pub(crate) type GameSaveAnswer = Result<GameSaveWritten, String>;
