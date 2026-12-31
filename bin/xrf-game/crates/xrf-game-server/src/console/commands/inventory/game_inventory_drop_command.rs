use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory drop`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryDropArguments {
  /// Id of the held item, as `inventory` shows it
  pub(crate) item: u64,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory drop <item> [owner]`: drops a held item. Goes through the loop, so it is recorded, and refused during
/// replays.
pub(crate) struct GameInventoryDropCommand;

impl CommandDeclaration for GameInventoryDropCommand {
  const NAME: &'static str = "drop";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "drops a held item, which falls to the ground: the player's half a metre ahead, a \
    creature's at its feet. A quest item is refused";

  type Availability = Development;
  type Arguments = GameInventoryDropArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryDropCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryDropArguments) -> ConsoleReply {
    GameInventoryCommands::send(line, arguments.owner, InventoryCommand::Drop { item: arguments.item })
  }
}
