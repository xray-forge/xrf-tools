use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::InventoryCommand;

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// What `inventory take_all` takes: the box or body emptied, and the owner taking what it holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryTakeAllArguments {
  /// The open inventory box's or dead stalker's id, as find shows it
  pub(crate) holder: u64,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory take_all <holder> [owner]`, a verb of the inventory group and the search window's take all: has a living
/// owner take what a box or a body holds as the tick takes it, through the loop, recorded and refused during replays.
pub(crate) struct GameInventoryTakeAllCommand;

impl CommandDeclaration for GameInventoryTakeAllCommand {
  const NAME: &'static str = "take_all";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "has a living owner take every item out of an open inventory box or a dead stalker's \
    body it searches, the player within 3 m, each placed as a take places it; one it may not take stays, refused \
    where all of them do";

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
