use std::convert::Infallible;

use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
use xrf_game_state::{GameCommand, GameLevelEntry};

/// Command as a recording keeps it: a level replacement by its level's name, which a replay builds again.
pub(crate) type GameRecordedCommand = GameCommand<GameRecordedLevel>;

/// Level a recorded level replacement entered, by its game graph name; a replay builds it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GameRecordedLevel {
  pub(crate) level: String,
}

impl GameRecordedLevel {
  /// Creates the recorded form of `command`, a level it enters kept by name.
  pub(crate) fn record_command(command: &GameCommand) -> GameRecordedCommand {
    let Ok(recorded) = command.borrow_level().try_map_level(|entry| {
      Ok::<_, Infallible>(Self {
        level: entry.level.name.clone(),
      })
    });

    recorded
  }

  /// Returns the game command `recorded` keeps, building a level entered with `load`.
  ///
  /// # Errors
  ///
  /// Returns `load`'s error for a level that does not build.
  pub(crate) fn build_command(
    recorded: GameRecordedCommand,
    load: &mut impl FnMut(&str) -> XrfResult<GameLevelEntry>,
  ) -> XrfResult<GameCommand> {
    recorded.try_map_level(|level| load(&level.level).map(Box::new))
  }
}
