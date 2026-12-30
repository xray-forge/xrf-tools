use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory take_all`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryTakeAllArguments {
  /// Id of the open inventory box or dead creature, as `find` shows it
  pub(crate) holder: u64,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory take_all <holder> [owner]`: makes a living owner take everything a box or a body holds when the tick
/// takes the command. Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameInventoryTakeAllCommand;

impl CommandDeclaration for GameInventoryTakeAllCommand {
  const NAME: &'static str = "take_all";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "moves every item of an open inventory box, dead creature or bag to a living owner, each \
    placed as a taken item is. The player reaches it within 3 m. Items the owner may not take stay, and the command \
    is refused when that is all of them";

  type Availability = Development;
  type Arguments = GameInventoryTakeAllArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryTakeAllCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryTakeAllArguments) -> ConsoleReply {
    GameInventoryCommands::send(
      line,
      arguments.owner,
      InventoryCommand::TakeAll {
        holder: arguments.holder,
      },
    )
  }
}
