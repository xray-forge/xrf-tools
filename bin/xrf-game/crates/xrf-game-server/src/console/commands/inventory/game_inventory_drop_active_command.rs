use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// What `inventory drop_active` takes: the owner dropping what it holds in hand.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryDropActiveArguments {
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory drop_active [owner]`, a verb of the inventory group and the drop key's act (`kDROP`): drops the item in
/// hand as the tick takes it, through the loop, recorded and refused during replays.
pub(crate) struct GameInventoryDropActiveCommand;

impl CommandDeclaration for GameInventoryDropActiveCommand {
  const NAME: &'static str = "drop_active";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "drops the item in hand, landing as a dropped item does; refused with nothing in hand, \
    for a quest item and in a slot that always keeps its item";

  type Availability = Development;
  type Arguments = GameInventoryDropActiveArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryDropActiveCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryDropActiveArguments) -> ConsoleReply {
    GameInventoryCommands::send(line, arguments.owner, InventoryCommand::DropActive)
  }
}
