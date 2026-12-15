use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `bind` takes: the action, the key to bind it to, and whether that is its second key.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameBindArguments {
  /// The action to bind, by its X-Ray name
  #[argument(supplied = GameBindCommand::ACTIONS)]
  pub(crate) action: String,
  /// The key, one word by SDL's name or X-Ray's, none to restore the tree's; the action's keys shown with none
  #[argument(usage = "[key|none]")]
  pub(crate) key: Option<String>,
  /// Bind the action's second key in place of its main one
  #[argument(keyword)]
  pub(crate) second: bool,
}

/// `bind <action> [key|none] [second]`, X-Ray's `bind` and `bind_sec` in one: binds an action's main key, or its second
/// with `second`, in place of the tree's, stored as `input.bindings` and `input.bindings_secondary`; with no key shows
/// both. The key is one word, so a key SDL names in two (`Left Shift`) is given by X-Ray's name (`kLSHIFT`). The
/// action is a word of the list the console supplies, every action `GameAction` binds.
pub(crate) struct GameBindCommand;

impl GameBindCommand {
  /// The supplied list of the actions a key binds, which the console lists with what each does.
  pub(crate) const ACTIONS: &'static str = "actions";
}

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
