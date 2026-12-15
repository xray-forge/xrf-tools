use serde::{Deserialize, Serialize};

use crate::description::game_availability::GameAvailability;

/// One option or positional argument of the game's command line, as its parser knows it and its help shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLaunchOptionDescription {
  /// An option's long name, written after two dashes (`root` of `--root`), or a positional argument's own (`spawn`).
  pub name: String,
  /// What it does, as the command line's help says it.
  pub help: String,
  /// The name its value goes by in the help (`SPAWN`); none for a flag.
  pub value_name: Option<String>,
  /// The values it takes where it takes one of a list (`on`, `off`); empty where any value of its kind is taken.
  pub possible_values: Vec<String>,
  /// The value it stands for when not given, where it has one.
  pub default: Option<String>,
  /// Whether it takes no value, standing for itself (`--paused`).
  #[serde(rename = "flag")]
  pub is_flag: bool,
  /// Whether the command line must name it, as `start` its spawn.
  #[serde(rename = "required")]
  pub is_required: bool,
  /// Which runs take it: every run (`release`), or development runs only (`development`), any other refusing it with
  /// the usage (`--paused`).
  pub availability: GameAvailability,
}
