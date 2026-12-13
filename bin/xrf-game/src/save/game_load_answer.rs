use crate::save::game_load_outcome::GameLoadOutcome;

/// Answer to a load: what it did with the save, or why it was not loaded.
pub(crate) type GameLoadAnswer = Result<GameLoadOutcome, String>;
