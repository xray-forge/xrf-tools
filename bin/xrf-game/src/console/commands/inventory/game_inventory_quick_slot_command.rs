use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, QuickSlots};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory quick_slot` takes: the quick slot, the section it names or none, and the owner whose slot it is.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryQuickSlotArguments {
  /// The quick slot by its number, as its quick_use key numbers it
  #[argument(min = 1, max = QuickSlots::COUNT, usage = "<1-4>")]
  pub(crate) slot: u8,
  /// The eatable item section the slot names; none empties it
  #[argument(usage = "<section|none>")]
  pub(crate) section: String,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory quick_slot <1-4> <section|none> [owner]`, a verb of the inventory group: names an eatable section in a
/// quick slot, or empties it, through the loop, as dropping an item on the actor menu's quick slot does, recorded and
/// refused during replays.
pub(crate) struct GameInventoryQuickSlotCommand;

impl GameInventoryQuickSlotCommand {
  /// The word emptying the slot in place of a section.
  const NONE: &'static str = "none";

  /// The inventory's command for `arguments`: the slot naming their section, or emptied for `none`.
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
  const ABOUT: &'static str = "names an eatable item section in a quick slot, or empties it with none, as dropping an \
    item on the actor menu's quick slot does; the slot keeps the section once none is carried";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryQuickSlotArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryQuickSlotCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryQuickSlotArguments) -> ConsoleReply {
    let owner: Option<u64> = arguments.owner;

    GameInventoryCommands::send(state, owner, Self::create_command(arguments))
  }
}
