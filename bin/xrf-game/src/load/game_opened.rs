use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImage;

use crate::host::game_host::GameHost;
use crate::load::game_opened_session::GameOpenedSession;

/// Messages from an opening game, in order: the run's host once built, the level picture once the actor's level is
/// known, then the session or why it failed.
pub(crate) enum GameOpened {
  /// Host built for the run by this opening, kept by the flow whether the game opens or not.
  Host(Arc<GameHost>),
  Picture(OverlayImage),
  Session(Box<XrfResult<GameOpenedSession>>),
}
