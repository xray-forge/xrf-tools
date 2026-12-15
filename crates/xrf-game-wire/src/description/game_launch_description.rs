use serde::{Deserialize, Serialize};

use crate::description::game_launch_option_description::GameLaunchOptionDescription;
use crate::description::game_launch_verb_description::GameLaunchVerbDescription;

/// The command line the game starts with, as its parser knows it: the options of the bare command line, which opens
/// the menu, and the verbs that run anything else (`start <spawn>`), each in the order its help lists them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLaunchDescription {
  /// The bare command line's options, `--help` and `--version` among them; a verb takes none of them before its name.
  pub options: Vec<GameLaunchOptionDescription>,
  /// Its verbs, `help` among them, each with its own arguments and options.
  pub verbs: Vec<GameLaunchVerbDescription>,
}
