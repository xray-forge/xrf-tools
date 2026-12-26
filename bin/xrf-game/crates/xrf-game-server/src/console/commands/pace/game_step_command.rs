use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::console::game_server_pace::GameServerPace;

/// Arguments of `step`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameStepArguments {
  /// The ticks to run, one unless given
  #[argument(min = 1, max = GameServerPace::MOST_TICKS)]
  pub ticks: Option<u64>,
}

/// `step [ticks]`: runs a number of ticks at the game's rate, then holds the game under the developer pause. Never
/// recorded, and taken during replays.
pub struct GameStepCommand;

impl GameStepCommand {
  /// Ticks of a step with no count given.
  const DEFAULT_TICKS: u64 = 1;
}

impl CommandDeclaration for GameStepCommand {
  const NAME: &'static str = "step";
  const ABOUT: &'static str = "runs the game a number of ticks, one unless given, at its rate, then pauses it";

  type Availability = Development;
  type Arguments = GameStepArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameStepCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameStepArguments) -> ConsoleReply {
    line.with_pace(|pace| pace.step(arguments.ticks.unwrap_or(Self::DEFAULT_TICKS)))
  }
}
