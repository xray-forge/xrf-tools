use serde::{Deserialize, Serialize};
use xrf_game_command::CommandArguments;

/// Arguments of `help`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct ConsoleHelpArguments {
  /// Name of a group, command or variable; every command by default
  #[argument(rest)]
  pub name: Option<String>,
}
