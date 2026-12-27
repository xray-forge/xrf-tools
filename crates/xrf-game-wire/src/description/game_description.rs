use serde::{Deserialize, Serialize};

use crate::description::game_console_description::GameConsoleDescription;
use crate::description::game_launch_description::GameLaunchDescription;
use crate::description::game_read_description::GameReadDescription;
use crate::description::game_script_description::GameScriptDescription;

/// Machine-readable description of a game build's interfaces: its command line (`launch`), its console's commands
/// (`console`), its reads (`reads`) and its scripts' API (`script`), with arguments and answers as JSON Schema.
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
  /// Commands of the console.
  pub console: GameConsoleDescription,
  /// Reads of the running game, in the game's order.
  pub reads: Vec<GameReadDescription>,
  /// Native API of scripts.
  pub script: GameScriptDescription,
}

impl GameDescription {
  /// Version of the format this crate writes, raised by a change that a reader of the previous version would misread.
  pub const FORMAT_VERSION: u32 = 3;

  /// Creates the description of a build from its command line, console, reads and script API, in this crate's format
  /// version.
  pub fn new(
    launch: GameLaunchDescription,
    console: GameConsoleDescription,
    reads: Vec<GameReadDescription>,
    script: GameScriptDescription,
  ) -> Self {
    Self {
      format_version: Self::FORMAT_VERSION,
      launch,
      console,
      reads,
      script,
    }
  }
}
