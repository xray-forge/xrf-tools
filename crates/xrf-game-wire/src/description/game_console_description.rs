use serde::{Deserialize, Serialize};

use crate::description::game_console_command_description::GameConsoleCommandDescription;

/// The game console's commands: every one a line runs in the build described, by whole name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConsoleDescription {
  /// Its commands, `help` among them, ordered by whole name.
  pub commands: Vec<GameConsoleCommandDescription>,
}
