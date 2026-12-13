use xrf_game_save::{SaveName, SaveRead};

/// Answer to a save's read off the main thread: the save's name and what was read, or why nothing was.
pub(crate) type GameSaveReadAnswer = Result<(SaveName, SaveRead), String>;
