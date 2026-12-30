use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, ItemPlace};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory move`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryMoveArguments {
  /// Id of the held item, as `inventory` shows it
  pub(crate) item: u64,
  /// New place of the item: a slot, as `inventory slots` names them, or the pack
  #[argument(usage = "<slot|pack>")]
  pub(crate) place: String,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory move <item> <slot|pack> [owner]`: moves a held item to a slot or the pack. Goes through the loop, so it
/// is recorded, and refused during replays.
pub(crate) struct GameInventoryMoveCommand;

impl GameInventoryMoveCommand {
  /// Creates the inventory command of `arguments`; the pack is no slot.
  pub(crate) fn create_command(arguments: GameInventoryMoveArguments) -> InventoryCommand {
    InventoryCommand::Move {
      item: arguments.item,
      slot: (arguments.place != ItemPlace::PACK).then_some(arguments.place),
    }
  }
}

impl CommandDeclaration for GameInventoryMoveCommand {
  const NAME: &'static str = "move";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "moves a held item to a slot or the pack, as dragging it in the inventory does. The \
    slot takes the items that fit it while it has a place left. In a full slot of one place, the item there goes to the \
    pack";

  type Availability = Development;
  type Arguments = GameInventoryMoveArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryMoveCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryMoveArguments) -> ConsoleReply {
    let owner: Option<u64> = arguments.owner;

    GameInventoryCommands::send(line, owner, Self::create_command(arguments))
  }
}
