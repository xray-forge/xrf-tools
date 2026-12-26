use crate::level::game_level::GameLevel;
use crate::session::game_session::GameSession;

/// Opened session with its level.
pub(crate) struct GameLevelSession {
  /// Session on the level.
  pub(crate) session: GameSession,
  /// Level the session plays on. Its snapshot holds the visuals the session's bodies and shells read.
  pub(crate) level: GameLevel,
}
