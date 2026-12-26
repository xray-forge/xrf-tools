use xrf_error::XrfResult;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_run_host::GameRunHost;

/// Message of an opening game. The run's host comes once built, then the level's picture, then the session or its
/// error.
pub(crate) enum GameOpened<P: GameLoadParts> {
  /// Host this opening built, which the server keeps even when the game does not open.
  Host(GameRunHost<P>),
  Picture(P::Picture),
  Session(Box<XrfResult<GameOpenedSession<P>>>),
}
