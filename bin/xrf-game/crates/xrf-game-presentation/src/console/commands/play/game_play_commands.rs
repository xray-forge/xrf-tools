use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::play::game_hooks_command::GameHooksCommand;
use crate::console::commands::play::game_menu_command::GameMenuCommand;
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_start_command::GameStartCommand;
use crate::console::commands::play::game_status_command::GameStatusCommand;
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::commands::play::game_travel_command::GameTravelCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for play as a whole: starting a game from a spawn and stopping it, as X-Ray's `start` and
/// `disconnect`, the menu, travelling to another level, quitting, status and hook points.
pub(crate) struct GamePlayCommands;

impl GamePlayCommands {
  /// Registers play commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameMenuCommand>());
    registry.register(ConsoleCommand::of::<GameStartCommand>());
    registry.register(ConsoleCommand::of::<GameTravelCommand>());
    registry.register(ConsoleCommand::of::<GameStopCommand>());
    registry.register(ConsoleCommand::of::<GameQuitCommand>());
    registry.register(ConsoleCommand::of::<GameStatusCommand>());
    registry.register(ConsoleCommand::of::<GameHooksCommand>());
  }
}
