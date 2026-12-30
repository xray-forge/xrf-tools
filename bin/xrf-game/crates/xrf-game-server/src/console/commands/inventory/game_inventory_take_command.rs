use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory take`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryTakeArguments {
  /// Id of the item, as `find` or `inventory` shows it
  pub(crate) item: u64,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory take <item> [owner]`: makes an owner take an item. Goes through the loop, so it is recorded, and refused
/// during replays.
pub(crate) struct GameInventoryTakeCommand;

impl CommandDeclaration for GameInventoryTakeCommand {
  const NAME: &'static str = "take";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "takes an item into the first slot that fills with it, or the pack. The item is \
    free, or is in an open inventory box, a dead creature or a bag. The player reaches a \
    free item within 2 m, and a box or body within 3 m";

  type Availability = Development;
  type Arguments = GameInventoryTakeArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryTakeCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryTakeArguments) -> ConsoleReply {
    GameInventoryCommands::send(line, arguments.owner, InventoryCommand::Take { item: arguments.item })
  }
}
