use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory wield` takes: the slot, and the owner wielding it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryWieldArguments {
  /// The slot to take in hand by its number, put away when in hand already; 0 puts everything away
  pub(crate) slot: u8,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory wield <slot> [owner]`, a verb of the inventory group and the slot keys' act (`CInventory::Action`'s
/// `kWPN_1` to `kWPN_6`): takes a slot's item in hand, or puts it away, through the loop, recorded and refused during
/// replays.
pub(crate) struct GameInventoryWieldCommand;

impl CommandDeclaration for GameInventoryWieldCommand {
  const NAME: &'static str = "wield";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "takes a slot in hand, or puts it away when in hand already; slot 0 puts everything away";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryWieldArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryWieldCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryWieldArguments) -> ConsoleReply {
    GameInventoryCommands::send(
      state,
      arguments.owner,
      InventoryCommand::Activate { slot: arguments.slot },
    )
  }
}
