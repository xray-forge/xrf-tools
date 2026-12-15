use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_wire::{CommandAvailability, CommandDeclaration};

use crate::console::commands::settings::game_bind_arguments::GameBindArguments;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `bind <action> [key|none] [second]`, X-Ray's `bind` and `bind_sec` in one: binds an action's main key, or its second
/// with `second`, in place of the tree's, stored as `input.bindings` and `input.bindings_secondary`; with no key shows
/// both. The key is one word, so a key SDL names in two (`Left Shift`) is given by X-Ray's name (`kLSHIFT`). The
/// action is the word of a list the game holds, every action `GameAction` binds.
pub(crate) struct GameBindCommand;

impl CommandDeclaration for GameBindCommand {
  const NAME: &'static str = "bind";
  const ABOUT: &'static str = "binds an action to a key in place of the tree's, a key by SDL's name or X-Ray's, none \
    to restore the tree's, its second key with second; with no key shows both of the action's";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = GameBindArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameBindCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameBindArguments) -> ConsoleReply {
    ConsoleReply::Now(state.bind(&arguments.action, arguments.key.as_deref(), arguments.second))
  }
}
