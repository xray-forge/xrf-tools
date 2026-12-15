use serde::{Deserialize, Serialize};

use crate::description::game_launch_option_description::GameLaunchOptionDescription;

/// One verb of the game's command line (`start`, `verify`), the word after the program's name, as its parser knows it
/// and its help shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLaunchVerbDescription {
  /// The verb as written (`export-shaders`).
  pub name: String,
  /// What it runs, as its help says it.
  pub about: String,
  /// Its positional arguments in the order written, each in an option's shape, named by its own name (`spawn`).
  pub arguments: Vec<GameLaunchOptionDescription>,
  /// Its options, `--help` among them.
  pub options: Vec<GameLaunchOptionDescription>,
}
