use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory use`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryUseArguments {
  /// Id of the held item, as `inventory` shows it
  pub(crate) item: u64,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory use <item> [owner]`: makes a living owner eat, drink or apply a held item. Goes through the loop, so it
/// is recorded, and refused during replays.
pub(crate) struct GameInventoryUseCommand;

impl CommandDeclaration for GameInventoryUseCommand {
  const NAME: &'static str = "use";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "makes a living owner eat, drink or apply a held item at the next tick. The item loses \
    one use and its effects start. A spent item is removed if its definition says so";

  type Availability = Development;
  type Arguments = GameInventoryUseArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryUseCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryUseArguments) -> ConsoleReply {
    GameInventoryCommands::send(line, arguments.owner, InventoryCommand::Use { item: arguments.item })
  }
}
