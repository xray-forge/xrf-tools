use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::hud::game_hud_command::GameHudCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for the HUD's visible parts.
///
/// They belong to presentation, so they are not recorded and work without a game, while paused and during replays.
pub(crate) struct GameHudCommands;

impl GameHudCommands {
  /// Registers the HUD commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameHudCommand>());
  }
}
