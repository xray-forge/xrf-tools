use crate::level::game_level::GameLevel;
use crate::session::game_session::GameSession;

/// A session `GameSessionOpening` opened, with the level it opened on, which the caller presents the session by.
pub(crate) struct GameLevelSession {
  /// The simulation's session on the level.
  pub(crate) session: GameSession,
  /// The level the session plays on, as `xrf-level-source` read it: its snapshot holds the visuals the session's
  /// bodies and shells read through for the whole game.
  pub(crate) level: GameLevel,
}
