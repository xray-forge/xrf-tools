use serde::{Deserialize, Serialize};

use crate::description::game_availability::GameAvailability;

/// Option or positional argument of the game's command line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLaunchOptionDescription {
  /// Long name of an option without its dashes (`root` for `--root`), or the name of a positional argument (`spawn`).
  pub name: String,
  /// Text of the option in the command line's help.
  pub help: String,
  /// Name of the value in the help (`SPAWN`); `None` for a flag.
  pub value_name: Option<String>,
  /// Values the option is limited to (`on`, `off`); empty when any value of its kind is taken.
  pub possible_values: Vec<String>,
  /// Value used when the option is not given; `None` when it has no default.
  pub default: Option<String>,
  /// Whether the option takes no value (`--paused`).
  #[serde(rename = "flag")]
  pub is_flag: bool,
  /// Whether the command line must give it, like the spawn of `start`.
  #[serde(rename = "required")]
  pub is_required: bool,
  /// Runs that take the option: every run (`release`), or development runs only (`development`). A release run refuses
  /// a development option with the usage (`--paused`).
  pub availability: GameAvailability,
}
