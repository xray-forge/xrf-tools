use serde::{Deserialize, Serialize};

use crate::description::game_console_description::GameConsoleDescription;
use crate::description::game_launch_description::GameLaunchDescription;
use crate::description::game_read_description::GameReadDescription;

/// The game's machine-readable account of its interfaces as one build holds them, a section each: the command line it
/// starts with (`launch`), its console's commands (`console`) and its reads (`reads`), their arguments and answers as
/// JSON Schema, so documentation, script annotations and an agent's tools are generated from it rather than restated,
/// as Godot's `--dump-extension-api` and Unreal Remote Control's `describe` give theirs. The game builds it from what
/// it holds and gives it when asked (`xrf-game help --json`); this crate owns only its format, plain data naming no
/// game type. It is deterministic: entries in a stable order and no path, time or fact of the machine it runs on, so
/// two builds holding the same interfaces describe them alike (`GameDescriptionDigest`). A later section, such as the
/// script API, is a field beside these.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDescription {
  /// The version of the format it is written in, [`Self::FORMAT_VERSION`] where this crate wrote it.
  pub format_version: u32,
  /// The command line the game starts with.
  pub launch: GameLaunchDescription,
  /// The console's commands.
  pub console: GameConsoleDescription,
  /// The reads of the running game, in the game's order.
  pub reads: Vec<GameReadDescription>,
}

impl GameDescription {
  /// The version of the format this crate writes, raised by a change a reader of the one before would misread.
  pub const FORMAT_VERSION: u32 = 2;

  /// The description of a build's command line `launch`, console `console` and `reads`, in this crate's format version.
  pub fn new(launch: GameLaunchDescription, console: GameConsoleDescription, reads: Vec<GameReadDescription>) -> Self {
    Self {
      format_version: Self::FORMAT_VERSION,
      launch,
      console,
      reads,
    }
  }
}
