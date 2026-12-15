use serde::{Deserialize, Serialize};

use crate::description::game_launch_option_description::GameLaunchOptionDescription;

/// The command line the game starts with, as its parser knows it: every option, in the order its help lists them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLaunchDescription {
  /// Its options, `--help` and `--version` among them.
  pub options: Vec<GameLaunchOptionDescription>,
}
