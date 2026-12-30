use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, QuickSlots};

use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `inventory quick_use`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInventoryQuickUseArguments {
  /// Number of the quick slot, as in its quick_use key
  #[argument(min = 1, max = QuickSlots::COUNT, usage = "<1-4>")]
  pub(crate) slot: u8,
  /// Id of the owner, as `find` shows it; the player by default
  pub(crate) owner: Option<u64>,
}

/// `inventory quick_use <1-4> [owner]`, the action of the `quick_use_N` keys: uses an item of the quick slot's entity.
/// Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameInventoryQuickUseCommand;

impl CommandDeclaration for GameInventoryQuickUseCommand {
  const NAME: &'static str = "quick_use";
  const GROUP: Option<&'static str> = Some(GameInventoryCommands::INVENTORY);
  const ABOUT: &'static str = "uses the item of a quick slot at the next tick, as its quick_use key does: the first \
    one of the entity with a use left, from a slot that is not drawn, then the pack";

  type Availability = Development;
  type Arguments = GameInventoryQuickUseArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameInventoryQuickUseCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameInventoryQuickUseArguments) -> ConsoleReply {
    GameInventoryCommands::send(
      line,
      arguments.owner,
      InventoryCommand::UseQuick { slot: arguments.slot },
    )
  }
}
