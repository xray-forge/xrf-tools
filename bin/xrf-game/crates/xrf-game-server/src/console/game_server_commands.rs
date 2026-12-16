use xrf_game_console::ConsoleRegistry;

use crate::console::commands::log::game_log_commands::GameLogCommands;
use crate::console::commands::pace::game_pace_commands::GamePaceCommands;
use crate::console::commands::state::game_state_commands::GameStateCommands;
use crate::console::commands::time::game_time_commands::GameTimeCommands;
use crate::console::game_server_family::GameServerFamily;

/// The server's console commands, registered by one registrar per system; presentation wraps them into its own.
pub struct GameServerCommands;

impl GameServerCommands {
  /// Creates the registry of the server's commands.
  pub fn create() -> ConsoleRegistry<GameServerFamily> {
    let mut registry: ConsoleRegistry<GameServerFamily> = ConsoleRegistry::default();

    GameTimeCommands::register(&mut registry);
    GamePaceCommands::register(&mut registry);
    GameStateCommands::register(&mut registry);
    GameLogCommands::register(&mut registry);

    registry
  }
}
