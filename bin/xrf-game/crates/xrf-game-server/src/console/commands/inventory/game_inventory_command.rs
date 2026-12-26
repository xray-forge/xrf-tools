use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::inventory::game_inventory_read::GameInventoryRead;

/// Arguments of `inventory`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryArguments {
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory [owner]`: lists the items of an owner, the player unless an id is given. Read between ticks, in
/// development runs only.
pub(crate) struct GameInventoryCommand;

impl CommandDeclaration for GameInventoryCommand {
  const NAME: &'static str = GameInventoryCommands::INVENTORY;
  const ABOUT: &'static str = "lists what an owner holds, the player unless an id is given: each item's id, section, \
    place and weight, with the weight carried against the carry limit";

  type Availability = Development;
  type Arguments = GameInventoryArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryArguments) -> ConsoleReply {
    line.ask(GameInventoryRead { owner: arguments.owner })
  }
}
