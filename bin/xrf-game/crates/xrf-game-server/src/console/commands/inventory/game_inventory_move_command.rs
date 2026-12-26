use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, ItemPlace};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory move`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryMoveArguments {
  /// Id of the held item, as `inventory` shows it
  pub(crate) item: u64,
  /// New place of the item: a slot number from 1, belt or ruck
  #[argument(usage = "<slot|belt|ruck>")]
  pub(crate) place: String,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory move <item> <slot|belt|ruck> [owner]`: moves a held item to a slot, the belt or the ruck. Goes through
/// the loop, so it is recorded, and refused during replays.
pub(crate) struct GameInventoryMoveCommand;

impl GameInventoryMoveCommand {
  /// Word for the belt.
  const BELT: &'static str = "belt";

  /// Word for the ruck.
  const RUCK: &'static str = "ruck";

  /// Reads `word` as a place: a slot number from 1, `belt` or `ruck`. Any other word returns the reason it is refused.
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
  const ABOUT: &'static str = "moves a held item to a numbered slot, the belt or the ruck, as dragging it in the \
    inventory does. The item's own rules apply";

  type Availability = Development;
  type Arguments = GameInventoryMoveArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryMoveCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryMoveArguments) -> ConsoleReply {
    match Self::read_place(&arguments.place) {
      Ok(place) => GameInventoryCommands::send(
        line,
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
