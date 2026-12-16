use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::pace::game_pause_command::GamePauseCommand;
use crate::console::commands::pace::game_step_command::GameStepCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the loop's pause and steps. They are loop commands, not state: never recorded, usable during
/// replays, and taken at the next tick while paused.
pub(crate) struct GamePaceCommands;

impl GamePaceCommands {
  /// Registers pace commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GamePauseCommand>());
    registry.register(ConsoleCommand::of::<GameStepCommand>());
  }
}
