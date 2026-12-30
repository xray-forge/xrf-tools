use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory put`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryPutArguments {
  /// Id of the open inventory box or dead creature, as `find` shows it
  pub(crate) holder: u64,
  /// Id of the held item, as `inventory` shows it
  pub(crate) item: u64,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory put <holder> <item> [owner]`: makes a living owner put a held item into a box or a body. Goes through the
/// loop, so it is recorded, and refused during replays.
pub(crate) struct GameInventoryPutCommand;

impl CommandDeclaration for GameInventoryPutCommand {
  const NAME: &'static str = "put";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "moves a held item of a living owner into an open inventory box or the pack of a dead \
    stalker. A quest item is refused, and so is a box that accepts no items";

  type Availability = Development;
  type Arguments = GameInventoryPutArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryPutCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryPutArguments) -> ConsoleReply {
    GameInventoryCommands::send(
      line,
      arguments.owner,
      InventoryCommand::Put {
        holder: arguments.holder,
        item: arguments.item,
      },
    )
  }
}
