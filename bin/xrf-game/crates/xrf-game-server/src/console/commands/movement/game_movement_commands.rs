use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::movement::game_explode_command::GameExplodeCommand;
use crate::console::commands::movement::game_knockdown_command::GameKnockdownCommand;
use crate::console::commands::movement::game_launch_command::GameLaunchCommand;
use crate::console::commands::movement::game_noclip_command::GameNoclipCommand;
use crate::console::commands::movement::game_stagger_command::GameStaggerCommand;
use crate::console::commands::movement::game_throw_command::GameThrowCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the movement of creatures and thrown things. They go through the loop, so they are recorded and
/// replayed.
pub(crate) struct GameMovementCommands;

impl GameMovementCommands {
  /// Registers movement commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameNoclipCommand>());
    registry.register(ConsoleCommand::of::<GameLaunchCommand>());
    registry.register(ConsoleCommand::of::<GameKnockdownCommand>());
    registry.register(ConsoleCommand::of::<GameStaggerCommand>());
    registry.register(ConsoleCommand::of::<GameExplodeCommand>());
    registry.register(ConsoleCommand::of::<GameThrowCommand>());
  }
}
