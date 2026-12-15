use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, ItemPlace};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory move` takes: the held item, where it goes, and the owner moving it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryMoveArguments {
  /// The held item's id, as inventory shows it
  pub(crate) item: u64,
  /// Where it goes: a slot by its number from 1, belt or ruck
  #[argument(usage = "<slot|belt|ruck>")]
  pub(crate) place: String,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory move <item> <slot|belt|ruck> [owner]`, a verb of the inventory group: moves a held item to a slot, the
/// belt or the ruck through the loop, as dragging it in the inventory does, recorded and refused during replays.
pub(crate) struct GameInventoryMoveCommand;

impl GameInventoryMoveCommand {
  /// The word naming the belt as a place.
  const BELT: &'static str = "belt";

  /// The word naming the ruck as a place.
  const RUCK: &'static str = "ruck";

  /// Reads `word` as a place: a slot number from 1, `belt` or `ruck`, or says why it is none.
  pub(crate) fn read_place(word: &str) -> Result<ItemPlace, String> {
    match word {
      Self::BELT => Ok(ItemPlace::Belt),
      Self::RUCK => Ok(ItemPlace::Ruck),
      _ => word
        .parse::<u8>()
        .ok()
        .filter(|slot| *slot > 0)
        .map(ItemPlace::Slot)
        .ok_or_else(|| format!("'{word}' is no place: give a slot number from 1, belt or ruck")),
    }
  }
}

impl CommandDeclaration for GameInventoryMoveCommand {
  const NAME: &'static str = "move";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "moves a held item to a slot by its number, the belt or the ruck, as dragging it in \
    the inventory does, by the item's rules";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryMoveArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryMoveCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryMoveArguments) -> ConsoleReply {
    match Self::read_place(&arguments.place) {
      Ok(place) => GameInventoryCommands::send(
        state,
        arguments.owner,
        InventoryCommand::Move {
          item: arguments.item,
          place,
        },
      ),
      Err(reason) => ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    }
  }
}
