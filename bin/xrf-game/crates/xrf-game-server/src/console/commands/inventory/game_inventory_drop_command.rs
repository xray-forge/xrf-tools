use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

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
  const ABOUT: &'static str = "drops a held item, the player's half a metre ahead on the ground, a creature's at its \
    feet; a quest item is refused";

  type Availability = Development;
  type Arguments = GameInventoryDropArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryDropCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryDropArguments) -> ConsoleReply {
    GameInventoryCommands::send(line, arguments.owner, InventoryCommand::Drop { item: arguments.item })
  }
}
