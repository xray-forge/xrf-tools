use crate::save::game_save_written::GameSaveWritten;

/// Answer to a save: the save written, or why none was.
pub(crate) type GameSaveAnswer = Result<GameSaveWritten, String>;
