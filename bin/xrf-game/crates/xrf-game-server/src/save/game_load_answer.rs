use crate::save::game_load_outcome::GameLoadOutcome;

/// Answer to a load: its outcome, or the reason it failed.
pub(crate) type GameLoadAnswer = Result<GameLoadOutcome, String>;
