use xrf_error::XrfResult;
use xrf_game_developer::DeveloperImage;

use crate::load::game_travel_level::GameTravelLevel;

/// Messages from a level change reading, in order: the level's loading picture, then the level or why it failed.
pub(crate) enum GameTravelled {
  Picture(DeveloperImage),
  Level(Box<XrfResult<GameTravelLevel>>),
}
