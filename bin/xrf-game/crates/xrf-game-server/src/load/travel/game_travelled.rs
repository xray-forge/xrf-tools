use xrf_error::XrfResult;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::travel::game_travel_level::GameTravelLevel;

/// Messages from a level change reading, in order: the level's loading picture, then the level or why it failed.
pub(crate) enum GameTravelled<P: GameLoadParts> {
  Picture(P::Picture),
  Level(Box<XrfResult<GameTravelLevel<P>>>),
}
