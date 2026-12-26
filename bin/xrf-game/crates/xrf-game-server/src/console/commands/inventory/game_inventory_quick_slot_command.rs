use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, QuickSlots};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory quick_slot`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryQuickSlotArguments {
  /// Number of the quick slot, as in its quick_use key
  #[argument(min = 1, max = QuickSlots::COUNT, usage = "<1-4>")]
  pub(crate) slot: u8,
  /// Section of the eatable item; none empties the slot
  #[argument(usage = "<section|none>")]
  pub(crate) section: String,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory quick_slot <1-4> <section|none> [owner]`: assigns an eatable section to a quick slot, or empties the
/// slot. Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameInventoryQuickSlotCommand;

impl GameInventoryQuickSlotCommand {
  /// Word that empties the slot in place of a section.
  const NONE: &'static str = "none";

  /// Creates the inventory command of `arguments`; `none` empties the slot.
  pub(crate) fn create_command(arguments: GameInventoryQuickSlotArguments) -> InventoryCommand {
    InventoryCommand::SetQuick {
      slot: arguments.slot,
      section: Some(arguments.section).filter(|section| section != Self::NONE),
    }
  }
}

impl CommandDeclaration for GameInventoryQuickSlotCommand {
  const NAME: &'static str = "quick_slot";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "assigns an eatable item's section to a quick slot, as dropping an item on it in the \
    inventory does, or empties the slot with none. The slot keeps its section when no such item is left";

  type Availability = Development;
  type Arguments = GameInventoryQuickSlotArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryQuickSlotCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryQuickSlotArguments) -> ConsoleReply {
    let owner: Option<u64> = arguments.owner;

    GameInventoryCommands::send(line, owner, Self::create_command(arguments))
  }
}
