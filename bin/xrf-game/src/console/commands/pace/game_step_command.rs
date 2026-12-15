use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::context::game_console_pace::GameConsolePace;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `step` takes: how many ticks to run before pausing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameStepArguments {
  /// The ticks to run, one unless given
  #[argument(min = 1, max = GameConsolePace::MOST_TICKS)]
  pub(crate) ticks: Option<u64>,
}

/// `step [ticks]`: runs the game a number of ticks at its rate, then pauses it under the developer pause. A loop
/// command: never recorded, taken during replays.
pub(crate) struct GameStepCommand;

impl GameStepCommand {
  /// The ticks a step runs where none are given.
  const DEFAULT_TICKS: u64 = 1;
}

impl CommandDeclaration for GameStepCommand {
  const NAME: &'static str = "step";
  const ABOUT: &'static str = "runs the game a number of ticks, one unless given, at its rate, then pauses it";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameStepArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameStepCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameStepArguments) -> ConsoleReply {
    state.with_pace(|pace| pace.step(arguments.ticks.unwrap_or(Self::DEFAULT_TICKS)))
  }
}
