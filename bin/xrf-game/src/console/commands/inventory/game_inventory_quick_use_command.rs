use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, QuickSlots};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `inventory quick_use` takes: the quick slot, and the owner using what it names.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryQuickUseArguments {
  /// The quick slot by its number, as its quick_use key numbers it
  #[argument(min = 1, max = QuickSlots::COUNT, usage = "<1-4>")]
  pub(crate) slot: u8,
  /// The owner's id, as find shows it; the player unless given
  pub(crate) owner: Option<u64>,
}

/// `inventory quick_use <1-4> [owner]`, a verb of the inventory group and the `quick_use_N` keys' act: uses what a
/// quick slot names through the loop, recorded and refused during replays.
pub(crate) struct GameInventoryQuickUseCommand;

impl CommandDeclaration for GameInventoryQuickUseCommand {
  const NAME: &'static str = "quick_use";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "uses what a quick slot names as its quick_use key does: the first of its section with \
    a use left on the belt, then in the ruck, at the next tick";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameInventoryQuickUseArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInventoryQuickUseCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInventoryQuickUseArguments) -> ConsoleReply {
    GameInventoryCommands::send(
      state,
      arguments.owner,
      InventoryCommand::UseQuick { slot: arguments.slot },
    )
  }
}
