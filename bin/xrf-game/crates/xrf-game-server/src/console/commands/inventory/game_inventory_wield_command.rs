use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory wield`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryWieldArguments {
  /// Number of the slot to take in hand, or to put away if it is already there; 0 puts everything away
  pub(crate) slot: u8,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory wield <slot> [owner]`, the action of the slot keys (`kWPN_1` to `kWPN_6` in `CInventory::Action`): takes
/// a slot's item in hand, or puts it away. Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameInventoryWieldCommand;

impl CommandDeclaration for GameInventoryWieldCommand {
  const NAME: &'static str = "wield";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "takes the item of a slot in hand, or puts it away if it is already there. Slot 0 puts \
    everything away";

  type Availability = Development;
  type Arguments = GameInventoryWieldArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryWieldCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryWieldArguments) -> ConsoleReply {
    GameInventoryCommands::send(
      line,
      arguments.owner,
      InventoryCommand::Activate { slot: arguments.slot },
    )
  }
}
