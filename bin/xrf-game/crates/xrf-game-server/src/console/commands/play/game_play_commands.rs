use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::play::game_handlers_command::GameHandlersCommand;
use crate::console::commands::play::game_hooks_command::GameHooksCommand;
use crate::console::commands::play::game_preload_command::GamePreloadCommand;
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_start_command::GameStartCommand;
use crate::console::commands::play::game_status_command::GameStatusCommand;
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::commands::play::game_travel_command::GameTravelCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the whole game: start and stop, as X-Ray's `start` and `disconnect`, travel, preload, quit,
/// status, hook points and script handlers.
pub(crate) struct GamePlayCommands;

impl GamePlayCommands {
  /// Registers play commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameStartCommand>());
    registry.register(ConsoleCommand::of::<GameTravelCommand>());
    registry.register(ConsoleCommand::of::<GamePreloadCommand>());
    registry.register(ConsoleCommand::of::<GameStopCommand>());
    registry.register(ConsoleCommand::of::<GameQuitCommand>());
    registry.register(ConsoleCommand::of::<GameStatusCommand>());
    registry.register(ConsoleCommand::of::<GameHooksCommand>());
    registry.register(ConsoleCommand::of::<GameHandlersCommand>());
  }
}
