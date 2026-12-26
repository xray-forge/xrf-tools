use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory drop_active`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryDropActiveArguments {
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory drop_active [owner]`, the drop key's action (`kDROP`): drops the item in hand when the tick takes the
/// command. Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameInventoryDropActiveCommand;

impl CommandDeclaration for GameInventoryDropActiveCommand {
  const NAME: &'static str = "drop_active";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "drops the item in hand, as `inventory drop` does. Refused with nothing in hand, for a \
    quest item, and for a slot that always keeps its item";

  type Availability = Development;
  type Arguments = GameInventoryDropActiveArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryDropActiveCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryDropActiveArguments) -> ConsoleReply {
    GameInventoryCommands::send(line, arguments.owner, InventoryCommand::DropActive)
  }
}
