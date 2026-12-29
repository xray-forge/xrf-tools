use serde::{Deserialize, Serialize};

use crate::description::console::game_console_description::GameConsoleDescription;
use crate::description::definition::game_definition_kind_description::GameDefinitionKindDescription;
use crate::description::game_environment_variable_description::GameEnvironmentVariableDescription;
use crate::description::game_read_description::GameReadDescription;
use crate::description::launch::game_launch_description::GameLaunchDescription;
use crate::description::script::game_script_description::GameScriptDescription;
use crate::description::setting::game_settings_description::GameSettingsDescription;

/// Machine-readable description of a game build's interfaces, with arguments, values and answers as JSON Schema.
/// Documentation, script annotations and agent tools are generated from it.
///
/// The game builds the description and prints it for `xrf-game help --json`; this crate defines only the format, plain
/// data that names no game type. It is deterministic: entries have a stable order and it holds no path, time or machine
/// detail, so builds with the same interfaces have the same description
/// ([`GameDescriptionDigest`](crate::GameDescriptionDigest)).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDescription {
  /// Version of the format the description is written in; [`Self::FORMAT_VERSION`] when this crate wrote it.
  pub format_version: u32,
  /// Command line that starts the game.
  pub launch: GameLaunchDescription,
  /// Environment variables the game reads, in the order of the workspace's table.
  pub environment: Vec<GameEnvironmentVariableDescription>,
  /// Commands of the console.
  pub console: GameConsoleDescription,
  /// Settings, with their presets.
  pub settings: GameSettingsDescription,
  /// Reads of the running game, in the game's order.
  pub reads: Vec<GameReadDescription>,
  /// Native API of scripts.
  pub script: GameScriptDescription,
  /// Kinds of definition the game reads, by name.
  pub definitions: Vec<GameDefinitionKindDescription>,
}

impl GameDescription {
  /// Version of the format this crate writes, raised by a change that a reader of the previous version would misread.
  pub const FORMAT_VERSION: u32 = 3;
}

/// Describes a game with no interfaces, in this crate's format version.
impl Default for GameDescription {
  fn default() -> Self {
    Self {
      format_version: Self::FORMAT_VERSION,
      launch: GameLaunchDescription::default(),
      environment: Vec::new(),
      console: GameConsoleDescription::default(),
      settings: GameSettingsDescription::default(),
      reads: Vec::new(),
      script: GameScriptDescription::default(),
      definitions: Vec::new(),
    }
  }
}
