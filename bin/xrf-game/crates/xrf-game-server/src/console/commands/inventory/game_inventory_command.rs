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
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory [owner]`: lists the items of an owner, the player unless an id is given. Read between ticks, in
/// development runs only.
pub(crate) struct GameInventoryCommand;

impl CommandDeclaration for GameInventoryCommand {
  const NAME: &'static str = GameInventoryCommands::INVENTORY;
  const ABOUT: &'static str = "lists the items of an owner, the player by default, or what is in an item, as a bag: \
    the id, entity, place and weight of each, and the carried weight against the limit";

  type Availability = Development;
  type Arguments = GameInventoryArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryArguments) -> ConsoleReply {
    line.ask(GameInventoryRead { owner: arguments.owner })
  }
}
