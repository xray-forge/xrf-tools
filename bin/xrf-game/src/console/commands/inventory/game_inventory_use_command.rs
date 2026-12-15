use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory use` takes: the held item, and the owner using it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryUseArguments {
  /// The held item's id, as inventory shows it
  pub(crate) item: u64,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory use <item> [owner]`, a verb of the inventory group: has a living owner eat, drink or apply a held item
/// through the loop, recorded and refused during replays.
pub(crate) struct GameInventoryUseCommand;

impl CommandDeclaration for GameInventoryUseCommand {
  const NAME: &'static str = "use";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "has a living owner eat, drink or apply a held item at the next tick: one of its uses \
    taken, its effects put on, an item spent released where its section says so";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryUseArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryUseCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryUseArguments) -> ConsoleReply {
    GameInventoryCommands::send(state, arguments.owner, InventoryCommand::Use { item: arguments.item })
  }
}
