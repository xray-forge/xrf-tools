use serde::{Deserialize, Serialize};

use crate::description::launch::game_launch_option_description::GameLaunchOptionDescription;
use crate::description::launch::game_launch_verb_description::GameLaunchVerbDescription;

/// Command line that starts the game: the options of the bare command line, which opens the menu, and the verbs that
/// run anything else (`start <spawn>`), each in the order the help lists them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLaunchDescription {
  /// Options of the bare command line, `--help` and `--version` included. None of them may come before a verb.
  pub options: Vec<GameLaunchOptionDescription>,
  /// Verbs, `help` included, each with its own arguments and options.
  pub verbs: Vec<GameLaunchVerbDescription>,
}
