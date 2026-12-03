use serde::{Deserialize, Serialize};
use xrf_game_movement::MovementCommand;
use xrf_game_navigation::PatrolCommand;

use crate::state::game_command::GameCommand;
use crate::time::game_time_command::GameTimeCommand;

/// Command as a recording keeps it: the game commands that are plain values. A level change carries a level built
/// beside the loop, which no line can hold.
// todo: record a level change by the level's name, the replay opening that level again, once the game changes levels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameRecordedCommand {
  Movement(MovementCommand),
  /// Time change.
  Time(GameTimeCommand),
  /// Patrol walk started or ended.
  Patrol(PatrolCommand),
}

impl GameRecordedCommand {
  /// Creates the recorded form of `command`; `None` for one a recording cannot keep.
  pub fn of(command: &GameCommand) -> Option<Self> {
    match command {
      GameCommand::Movement(command) => Some(Self::Movement(*command)),
      GameCommand::Time(command) => Some(Self::Time(*command)),
      GameCommand::Patrol(command) => Some(Self::Patrol(command.clone())),
      GameCommand::ReplaceLevel(_) => None,
    }
  }
}

impl From<GameRecordedCommand> for GameCommand {
  fn from(command: GameRecordedCommand) -> Self {
    match command {
      GameRecordedCommand::Movement(command) => Self::Movement(command),
      GameRecordedCommand::Time(command) => Self::Time(command),
      GameRecordedCommand::Patrol(command) => Self::Patrol(command),
    }
  }
}
