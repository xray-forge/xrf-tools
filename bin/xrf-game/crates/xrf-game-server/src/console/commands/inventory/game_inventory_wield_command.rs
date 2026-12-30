use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory wield`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryWieldArguments {
  /// Slot to take in hand, or to put away if it is already there; none puts everything away
  #[argument(usage = "<slot|none>")]
  pub(crate) slot: String,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory wield <slot|none> [owner]`, as the key of an input action does (`CInventory::Action`): takes a slot's
/// item in hand, or puts it away. Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameInventoryWieldCommand;

impl GameInventoryWieldCommand {
  /// Word that empties the hands in place of a slot.
  const NONE: &'static str = "none";

  /// Creates the inventory command of `arguments`; `none` empties the hands.
  pub(crate) fn create_command(arguments: GameInventoryWieldArguments) -> InventoryCommand {
    InventoryCommand::Activate {
      slots: (arguments.slot != Self::NONE)
        .then_some(arguments.slot)
        .into_iter()
        .collect(),
    }
  }
}

impl CommandDeclaration for GameInventoryWieldCommand {
  const NAME: &'static str = "wield";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "takes the item of a slot in hand, or puts it away if it is already there. With none, \
    puts everything away";

  type Availability = Development;
  type Arguments = GameInventoryWieldArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryWieldCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryWieldArguments) -> ConsoleReply {
    let owner: Option<u64> = arguments.owner;

    GameInventoryCommands::send(line, owner, Self::create_command(arguments))
  }
}
