use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `bind`.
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

/// `bind <action> [key|none] [second]`: shows or sets an action's keys, as X-Ray's `bind` and `bind_sec` do.
///
/// The key is stored in `input.bindings`, or in `input.bindings_secondary` with `second`, and overrides the tree's;
/// `none` restores the tree's. The key must be one word, so a key SDL names in two (`Left Shift`) needs X-Ray's name
/// (`kLSHIFT`).
pub(crate) struct GameBindCommand;

impl GameBindCommand {
  /// Name of the supplied list of bindable actions.
  pub(crate) const ACTIONS: &'static str = "actions";
}

impl CommandDeclaration for GameBindCommand {
  const NAME: &'static str = "bind";
  const ABOUT: &'static str = "binds an action to a key in place of the tree's, a key by SDL's name or X-Ray's, none \
    to restore the tree's, its second key with second; with no key shows both of the action's";

  type Availability = Release;
  type Arguments = GameBindArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameBindCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameBindArguments) -> ConsoleReply {
    ConsoleReply::Now(state.bind(&arguments.action, arguments.key.as_deref(), arguments.second))
  }
}
