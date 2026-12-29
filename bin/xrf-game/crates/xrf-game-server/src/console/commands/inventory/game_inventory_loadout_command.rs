use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_state::{GameCommandKind, GameLoadoutCommand, GameWorldCommand};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory loadout`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryLoadoutArguments {
  /// Name of the loadout's definition
  pub(crate) loadout: String,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
  /// Removes everything the owner holds first, but for quest items
  #[argument(keyword)]
  pub(crate) replace: bool,
}

/// `inventory loadout <loadout> [owner] [replace]`: gives an owner the items of a loadout. Goes through the loop, so it
/// is recorded, and refused during replays.
pub(crate) struct GameInventoryLoadoutCommand;

impl CommandDeclaration for GameInventoryLoadoutCommand {
  const NAME: &'static str = "loadout";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str =
    "gives an owner the items of a defined loadout, beside what it holds or, with replace, instead of it";

  type Availability = Development;
  type Arguments = GameInventoryLoadoutArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryLoadoutCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryLoadoutArguments) -> ConsoleReply {
    let Some(owner) = GameInventoryCommands::find_owner(line, arguments.owner) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_PLAYER));
    };
    let done: String = format!("Object {owner} is given the loadout {}", arguments.loadout);

    line.send(
      GameCommandKind::World(GameWorldCommand::GiveLoadout(GameLoadoutCommand {
        owner,
        loadout: LoadoutChoice::Named(arguments.loadout),
        is_replacing: arguments.replace,
      })),
      &done,
    )
  }
}
