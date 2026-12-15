use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `pause` takes: whether to hold the game or run it, switched with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GamePauseArguments {
  /// Hold the game's ticks on or run them off; switched with none
  pub(crate) switch: Option<bool>,
}

/// `pause [on|off]`: holds the game under the developer pause, drawing on, or runs it again, as Escape and Pause do.
/// A loop command: never recorded, taken during replays. Every run holds it, a player's pause; `step` is development's.
pub(crate) struct GamePauseCommand;

impl CommandDeclaration for GamePauseCommand {
  const NAME: &'static str = "pause";
  const ABOUT: &'static str = "pauses the game's ticks, drawing on, or runs them again; switches with none, as Escape \
    and Pause do, a step running stopped where it stands";

  type Availability = Release;
  type Arguments = GamePauseArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GamePauseCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GamePauseArguments) -> ConsoleReply {
    state.with_pace(|pace| pace.pause(arguments.switch))
  }
}
