use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::inventory::game_inventory_read::GameInventoryRead;

/// What `inventory` takes: the owner whose inventory it lists.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryArguments {
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory [owner]`, the inventory group's own command: lists what an owner holds, the player unless an id is
/// given, read between ticks. A read of any owner's, so a development build's.
pub(crate) struct GameInventoryCommand;

impl CommandDeclaration for GameInventoryCommand {
  const NAME: &'static str = GameInventoryCommands::INVENTORY;
  const ABOUT: &'static str = "lists what an owner holds, the player unless an id is given: each item's id, section, \
    place and weight, with the weight carried against the carry limit";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameInventoryArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryArguments) -> ConsoleReply {
    state.ask(GameInventoryRead { owner: arguments.owner })
  }
}
