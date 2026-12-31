use serde::{Deserialize, Serialize};
use xrf_game_movement::MovementCamera;
use xrf_game_script::GameActionCommand;

use crate::difficulty::difficulty_command::DifficultyCommand;
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::time::game_time_command::GameTimeCommand;

/// Change of the world outside any creature's controller, made by a developer, a script or the game's flow. `L` is the
/// payload of a level replacement, as in [`crate::GameCommand`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameWorldCommand<L = Box<GameLevelEntry>> {
  /// Places the player's camera. A walking actor moves there with its feet below the standing eye height, faces as the
  /// camera does and then falls as physics allows.
  Pose(MovementCamera),
  /// Toggles the player between walking and flying, like noclip.
  Noclip,
  /// Changes game time: its factor, or an advance to a time of day.
  Time(GameTimeCommand),
  /// Replaces the played level from the next tick, with the player at its arrival and game progress kept.
  ReplaceLevel(L),
  /// Runs an action, as the world's rules run it. Whatever a rule may do as well goes this way.
  RunAction(GameActionCommand),
  /// Changes a difficulty of the game from the next ticks on, as X-Ray's options menu does in play; saves keep it.
  ChangeDifficulty(DifficultyCommand),
}

impl<L> GameWorldCommand<L> {
  /// Returns the command with its level payload borrowed and everything else copied.
  pub(crate) fn borrow_level(&self) -> GameWorldCommand<&L> {
    match self {
      Self::Pose(camera) => GameWorldCommand::Pose(*camera),
      Self::Noclip => GameWorldCommand::Noclip,
      Self::Time(command) => GameWorldCommand::Time(*command),
      Self::ReplaceLevel(level) => GameWorldCommand::ReplaceLevel(level),
      Self::RunAction(command) => GameWorldCommand::RunAction(command.clone()),
      Self::ChangeDifficulty(command) => GameWorldCommand::ChangeDifficulty(command.clone()),
    }
  }

  /// Returns the command with its level payload converted by `turn` and everything else unchanged.
  ///
  /// # Errors
  ///
  /// Returns the error of `turn`.
  pub(crate) fn try_map_level<M, E>(self, turn: impl FnOnce(L) -> Result<M, E>) -> Result<GameWorldCommand<M>, E> {
    Ok(match self {
      Self::Pose(camera) => GameWorldCommand::Pose(camera),
      Self::Noclip => GameWorldCommand::Noclip,
      Self::Time(command) => GameWorldCommand::Time(command),
      Self::ReplaceLevel(level) => GameWorldCommand::ReplaceLevel(turn(level)?),
      Self::RunAction(command) => GameWorldCommand::RunAction(command),
      Self::ChangeDifficulty(command) => GameWorldCommand::ChangeDifficulty(command),
    })
  }
}
