use serde::{Deserialize, Serialize};
use xrf_game_command::CommandArguments;

/// What `help` takes: the name of a group, a command (`time factor`) or a variable, every command listed with none.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct ConsoleHelpArguments {
  /// A group's, a command's or a variable's name; every command with none
  #[argument(rest)]
  pub name: Option<String>,
}
