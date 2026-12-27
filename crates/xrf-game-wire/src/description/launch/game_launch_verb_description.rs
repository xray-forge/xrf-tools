use serde::{Deserialize, Serialize};

use crate::description::launch::game_launch_option_description::GameLaunchOptionDescription;

/// Verb of the game's command line (`start`, `verify`), the word after the program's name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLaunchVerbDescription {
  /// Verb as written (`export-shaders`).
  pub name: String,
  /// Purpose of the verb, as its help states it.
  pub about: String,
  /// Positional arguments in written order, each under its own name (`spawn`).
  pub arguments: Vec<GameLaunchOptionDescription>,
  /// Options of the verb, `--help` included.
  pub options: Vec<GameLaunchOptionDescription>,
}
