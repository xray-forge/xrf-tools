use xrf_error::XrfResult;
use xrf_game_developer::DeveloperPicture;

use crate::session::game_session::GameSession;

/// Messages from an opening game, in order: the level picture once the tree is mounted, then the session or why it
/// failed.
pub(crate) enum GameOpened {
  Picture(DeveloperPicture),
  Session(Box<XrfResult<GameSession>>),
}
