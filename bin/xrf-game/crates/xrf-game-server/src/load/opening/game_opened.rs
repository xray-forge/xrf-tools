use xrf_error::XrfResult;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_run_host::GameRunHost;

/// Messages from an opening game, in order: the run's host once built, the level picture once the actor's level is
/// known, then the session or why it failed.
pub(crate) enum GameOpened<P: GameLoadParts> {
  /// Host built for the run by this opening, kept by the server whether the game opens or not.
  Host(GameRunHost<P>),
  Picture(P::Picture),
  Session(Box<XrfResult<GameOpenedSession<P>>>),
}
