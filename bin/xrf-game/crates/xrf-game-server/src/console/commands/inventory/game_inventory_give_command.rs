use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory give`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameInventoryGiveArguments {
  /// Section of the item, as the items panel lists it
  pub section: String,
  /// Id of the owner, as `find` shows it; the player by default
  pub owner: Option<u64>,
}

/// `inventory give <section> [owner]`: creates an item of a section in an owner's inventory. Goes through the loop, so
/// it is recorded, and refused during replays.
pub struct GameInventoryGiveCommand;

impl CommandDeclaration for GameInventoryGiveCommand {
  const NAME: &'static str = "give";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str =
    "creates an item of the section in an owner's inventory, placed as a taken item is. An ammo box is full";

  type Availability = Development;
  type Arguments = GameInventoryGiveArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryGiveCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryGiveArguments) -> ConsoleReply {
    let Some(owner) = GameInventoryCommands::find_owner(line, arguments.owner) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_PLAYER));
    };
    let done: String = format!("Object {owner} is given a {}", arguments.section);

    line.send(
      GameCommandKind::World(GameWorldCommand::Give {
        owner,
        section: arguments.section,
      }),
      &done,
    )
  }
}
