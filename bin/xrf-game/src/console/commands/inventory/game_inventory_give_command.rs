use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory give` takes: the section of the item to make, and the owner whose hands it is made in.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryGiveArguments {
  /// The item's section, as the items panel lists it
  pub(crate) section: String,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory give <section> [owner]`, a verb of the inventory group: makes an item of a section in an owner's hands
/// through the loop, a world command, recorded and refused during replays. The items panel runs it.
pub(crate) struct GameInventoryGiveCommand;

impl CommandDeclaration for GameInventoryGiveCommand {
  const NAME: &'static str = "give";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str =
    "makes an item of the section in an owner's hands, placed as a take places it, an ammo box full";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryGiveArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryGiveCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryGiveArguments) -> ConsoleReply {
    let Some(owner) = GameInventoryCommands::find_owner(state, arguments.owner) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameConsoleState::NO_PLAYER));
    };
    let done: String = format!("Object {owner} is given a {}", arguments.section);

    state.send(
      GameCommand::World(GameWorldCommand::Give {
        owner,
        section: arguments.section,
      }),
      &done,
    )
  }
}
