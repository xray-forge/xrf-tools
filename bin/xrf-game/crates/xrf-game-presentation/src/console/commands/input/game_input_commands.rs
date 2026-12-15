use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::input::game_window_input_command::GameWindowInputCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for whether window input plays. They belong to presentation, so they are not recorded and work
/// without a game, while paused and during replays.
pub(crate) struct GameInputCommands;

impl GameInputCommands {
  /// Registers window input commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameWindowInputCommand>());
  }
}
