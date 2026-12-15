use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory put` takes: the box or body put into, the item, and the owner putting it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryPutArguments {
  /// The open inventory box's or dead stalker's id, as find shows it
  pub(crate) holder: u64,
  /// The held item's id, as inventory shows it
  pub(crate) item: u64,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory put <holder> <item> [owner]`, a verb of the inventory group: has a living owner put a held item into a
/// box or a body through the loop, recorded and refused during replays.
pub(crate) struct GameInventoryPutCommand;

impl CommandDeclaration for GameInventoryPutCommand {
  const NAME: &'static str = "put";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "has a living owner put a held item into an open inventory box or a dead stalker's \
    body, a body's ruck; a box that takes nothing in and a quest item are refused";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryPutArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryPutCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryPutArguments) -> ConsoleReply {
    GameInventoryCommands::send(
      state,
      arguments.owner,
      InventoryCommand::Put {
        holder: arguments.holder,
        item: arguments.item,
      },
    )
  }
}
