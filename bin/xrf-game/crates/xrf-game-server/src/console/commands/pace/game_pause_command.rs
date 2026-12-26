use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `pause`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GamePauseArguments {
  /// Whether the game is paused; switches by default
  pub switch: Option<bool>,
}

/// `pause [on|off]`: holds the game under the developer pause, or runs it again; drawing goes on. Never recorded, and
/// taken during replays. Available in every run, unlike `step`.
pub struct GamePauseCommand;

impl CommandDeclaration for GamePauseCommand {
  const NAME: &'static str = "pause";
  const ABOUT: &'static str = "pauses the game's ticks or resumes them; switches by default, as Escape and Pause do. \
    Drawing goes on while paused, and a running step stops where it is";

  type Availability = Release;
  type Arguments = GamePauseArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GamePauseCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GamePauseArguments) -> ConsoleReply {
    line.with_pace(|pace| pace.pause(arguments.switch))
  }
}
