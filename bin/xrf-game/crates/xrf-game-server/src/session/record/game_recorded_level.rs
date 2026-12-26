use std::convert::Infallible;

use serde::{Deserialize, Serialize};
use xrf_game_state::GameCommand;

/// Command in a recording. A level replacement keeps only the level's name, and a replay reads the level again.
pub(crate) type GameRecordedCommand = GameCommand<GameRecordedLevel>;

/// Level a recorded level replacement entered, by its game graph name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GameRecordedLevel {
  pub(crate) level: String,
}

impl GameRecordedLevel {
  /// Creates the recorded form of `command`.
  pub(crate) fn record_command(command: &GameCommand) -> GameRecordedCommand {
    let Ok(recorded) = command.borrow_level().try_map_level(|entry| {
      Ok::<_, Infallible>(Self {
        level: entry.level.name.clone(),
      })
    });

    recorded
  }

  /// Returns the game command of `recorded`.
  ///
  /// # Errors
  ///
  /// Returns the level's name for a level replacement, which needs the level read again.
  pub(crate) fn read_command(recorded: GameRecordedCommand) -> Result<GameCommand, String> {
    recorded.try_map_level(|level| Err(level.level))
  }
}
