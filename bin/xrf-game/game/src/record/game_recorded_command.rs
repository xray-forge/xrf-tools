use serde::{Deserialize, Serialize};
use xrf_game_movement::MovementCommand;

use crate::state::game_command::GameCommand;
use crate::time::game_time_command::GameTimeCommand;

/// Command as a recording keeps it: the game commands that are plain values. A level change carries a level built
/// beside the loop, which no line can hold.
// todo: record a level change by the level's name, the replay opening that level again, once the game changes levels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameRecordedCommand {
  Movement(MovementCommand),
  /// Time change; older recordings hold none and replay unchanged, so it needs no new format version.
  Time(GameTimeCommand),
}

impl GameRecordedCommand {
  /// Creates the recorded form of `command`; `None` for one a recording cannot keep.
  pub fn of(command: &GameCommand) -> Option<Self> {
    match command {
      GameCommand::Movement(command) => Some(Self::Movement(*command)),
      GameCommand::Time(command) => Some(Self::Time(*command)),
      GameCommand::ReplaceLevel(_) => None,
    }
  }
}

impl From<GameRecordedCommand> for GameCommand {
  fn from(command: GameRecordedCommand) -> Self {
    match command {
      GameRecordedCommand::Movement(command) => Self::Movement(command),
      GameRecordedCommand::Time(command) => Self::Time(command),
    }
  }
}
