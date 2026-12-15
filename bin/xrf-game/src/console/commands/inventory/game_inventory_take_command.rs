use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory take` takes: the item, and the owner taking it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryTakeArguments {
  /// The item's id, as find or inventory shows it
  pub(crate) item: u64,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory take <item> [owner]`, a verb of the inventory group: has an owner take an item through the loop,
/// recorded and refused during replays.
pub(crate) struct GameInventoryTakeCommand;

impl CommandDeclaration for GameInventoryTakeCommand {
  const NAME: &'static str = "take";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "has an owner take an item, to its slot, the belt or the ruck by the item's rules: a \
    free one, the player within 2 m, or one out of an open inventory box or a dead stalker's body it searches, the \
    player within 3 m";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryTakeArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryTakeCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryTakeArguments) -> ConsoleReply {
    GameInventoryCommands::send(state, arguments.owner, InventoryCommand::Take { item: arguments.item })
  }
}
