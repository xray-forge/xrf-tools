use xrf_error::XrfResult;
use xrf_game_developer::DeveloperImage;

use crate::session::game_session::GameSession;

/// Messages from an opening game, in order: the level picture once the tree is mounted, then the session or why it
/// failed.
pub(crate) enum GameOpened {
  Picture(DeveloperImage),
  Session(Box<XrfResult<GameSession>>),
}
