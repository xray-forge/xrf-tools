use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::inventory::game_slots_read::GameSlotsRead;

/// Arguments of `inventory slots`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventorySlotsArguments {
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory slots [owner]`: lists the slots an owner's definition gives it. Read between ticks, in development runs
/// only.
pub(crate) struct GameInventorySlotsCommand;

impl CommandDeclaration for GameInventorySlotsCommand {
  const NAME: &'static str = "slots";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "lists the slots that the definition of an owner or an item gives it, the player's \
    by default, in the order they fill: the places in each, the equip types it takes, and what its item does there";

  type Availability = Development;
  type Arguments = GameInventorySlotsArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventorySlotsCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventorySlotsArguments) -> ConsoleReply {
    line.ask(GameSlotsRead { owner: arguments.owner })
  }
}
