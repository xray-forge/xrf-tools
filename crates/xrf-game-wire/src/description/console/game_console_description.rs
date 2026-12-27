use serde::{Deserialize, Serialize};

use crate::description::console::game_console_command_description::GameConsoleCommandDescription;

/// Commands of the game console that a line can run in the described build.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConsoleDescription {
  /// Commands ordered by full name, `help` included.
  pub commands: Vec<GameConsoleCommandDescription>,
}
