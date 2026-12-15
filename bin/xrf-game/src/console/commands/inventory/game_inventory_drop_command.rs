use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory drop` takes: the held item, and the owner dropping it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryDropArguments {
  /// The held item's id, as inventory shows it
  pub(crate) item: u64,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory drop <item> [owner]`, a verb of the inventory group: drops a held item through the loop, recorded and
/// refused during replays.
pub(crate) struct GameInventoryDropCommand;

impl CommandDeclaration for GameInventoryDropCommand {
  const NAME: &'static str = "drop";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str =
    "drops a held item, the player's half a metre ahead on the ground, a creature's at its feet";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryDropArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryDropCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryDropArguments) -> ConsoleReply {
    GameInventoryCommands::send(state, arguments.owner, InventoryCommand::Drop { item: arguments.item })
  }
}
