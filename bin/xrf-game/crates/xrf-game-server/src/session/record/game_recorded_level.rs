use std::convert::Infallible;

use serde::{Deserialize, Serialize};
use xrf_game_state::GameCommand;

/// Command as a recording keeps it: a level replacement by its level's name, which a replay reads again.
pub(crate) type GameRecordedCommand = GameCommand<GameRecordedLevel>;

/// Level a recorded level replacement entered, by its game graph name; a replay reads it again.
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

  /// Returns the game command `recorded` keeps.
  ///
  /// # Errors
  ///
  /// Returns the name of the level a level replacement enters, which only a level read again makes a command of.
  pub(crate) fn read_command(recorded: GameRecordedCommand) -> Result<GameCommand, String> {
    recorded.try_map_level(|level| Err(level.level))
  }
}
